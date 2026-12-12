# 截图配方（reports/shots/ 的复现记录）

## CARAVAN-REROUTE-ACTIVITY-V1

```powershell
godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen journey --out D:\Documents\Dev\jianghu\reports\shots\caravan_reroute_activity_v1.png --seed 1707 --after-move tile.qinghe.bamboo_road --journey-target tile.qinghe.abandoned_escort --frames 20
```

1280×720；25474 bytes；SHA-256
`5eba4f523bf226cc28661e27ffbec36b714c52b83f1f4f15193b509b504fb1cd`。截图工具先走一次真实
`move_to` 到竹林道，再调用与 Main 相同的 `journey_context` 投影废弃镖局路线；画面记录「戒备遇袭 / 可改道」、
替代清河镇的真实 1 天报价及 `改道·清河镇` 活动按钮。截图不提交改道、不额外消费 RNG、不写存档。

## CARAVAN-AMBUSH-ACTIVITY-V1

```powershell
godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen journey --out D:\Documents\Dev\jianghu\reports\shots\caravan_ambush_activity_v1.png --seed 1707 --frames 20
```

1280×720；24435 bytes；SHA-256
`19602565915c8efe9f972a7fa53de1cfe929b9ec5c1f741f6ba568f03fb1cd32`。截图工具调用与 Main 相同的
`journey_context` 投影，记录粗知竹林道上的「戒备遇袭」阶段、`匪患常有` 披露与「戒备前行」动作；
截图本身不提交活动、不消费 RNG、不写存档。

## WORLD-MAP-CONTROLLER-V10

```powershell
godot --path godot -s res://labs/skeleton_lab/world_map_controller_boundary_runner.gd -- --out D:\Documents\Dev\jianghu\reports\shots\world_map_controller_boundary_v10.png
```

1280×720；734171 bytes；SHA-256
`f32ee4b1dfb7b18402a5689f9f19bca889ba1b2473c9fda1c153eb104ea2e499`。runner 装载真实 WorldScreen，
以右肩键事件升至 3×，再以右摇杆事件推到东南 camera clamp 后抓取 framebuffer；不直接写 camera 字段、
不发 travel intent、不写存档。该图用于核对边界处地图仍覆盖全屏，HUD 与地图动作仍在画面内。

## WORLD-UI-WUXIA-V5

`godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --out D:/Documents/Dev/jianghu/reports/shots/world_ui_wuxia_v5.png --seed 7 --frames 18`

1280×720；SHA-256 `8b69afa48a6fa06a68a8c3e76d2684c1cbc9fe4cb5f808b786186a43322acd43`。PixelLab panel/tab jobs `048aec54-7812-4a5d-9e9b-52610d62d7cd` / `affdef44-61d3-4cb3-9c77-44adf41257d3`；精确 HUD bar drawing `d256147a-d5b5-440e-9b78-87eadbce385a`。记录暗玉固定 HUD、状态分隔、朱砂 active tab、轻量地图 chrome 与 asset-backed footer。

## WORLD-QINGHE-GROUND-V4

`godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --out D:/Documents/Dev/jianghu/reports/shots/world_qinghe_ground_v4.png --seed 7 --frames 18`

1280×720; SHA256 `6f49bb856b94e57351be3943cadf72b224eb45585b2c3eb692c5faea91276069`. Qinghe ground uses PixelLab atlas job `77a22b50-b379-42e7-8554-6e2d36e99b97`, sampled through 5×5 atomic footprints. No opaque landmark plates.

## WORLD-TILE-DIVE-V1 · 清河走廊与原子地块详图（2026-09-19）

```powershell
godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --out D:\Documents\Dev\jianghu\reports\shots\world_qinghe_embedded_v3.png --seed 7 --frames 18
godot --path godot -s res://labs/skeleton_lab/world_tile_dive_shot_runner.gd -- --cell 48,18 --out D:\Documents\Dev\jianghu\reports\shots\world_tile_dive_v1.png
```

产物 `world_qinghe_embedded_v3.png`，1280×720，SHA-256
`af55ebf7b8c0665d43d56093a426b0b26ec37d3fc4e9beaf3e6ef819020a2b8b`；产物
`world_tile_dive_v1.png`，1280×720，SHA-256
`8f6f1c2a976f7f73f1ce2393d7439e43b9ce3591b2c216c2339f8f172fc6c614`。前者记录清河七个 canonical
landmark 在东部黄河下游走廊的策展位置与 world drag/zoom；后者记录 atomic cell 48,18 的 76×26
deterministic sub-map、连续道路、建筑群、环境物、dummy NPC、局部 drag/zoom 与返回天下。

## WORLD-MAP-CHINA-V2 · 连续中国地理底图（2026-09-19）

```powershell
godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --out D:\Documents\Dev\jianghu\reports\shots\world_china_map_v2.png --seed 7 --frames 18
```

产物 `world_china_map_v2.png`，1280×720，SHA-256
`86495bfe433fa4e0fbd4a8587a56db212c8a215fc74717cc19c3df8408e32edb`。该图记录 640×360 逻辑目标下的
连续 688×384 中国地理表面、77×41 同源采样原子格、七个 authoritative landmark、PixelLab 八向旅人、
路线详情与 1×..3× 镜头控件。旧 `world_planet_overhaul.png` 保留为被替换的 mosaic 对照。

## WORLD-MAP-PLANET-V1 · 全幅星球地图（2026-09-19）

```powershell
godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --out D:\Documents\Dev\jianghu\reports\shots\world_planet_overhaul.png --seed 7 --frames 18
```

产物 `world_planet_overhaul.png`，1280×720，SHA-256
`bad7dce51512257c40de5c22b8d041c0090f11bd0634fac2aa9a631f1fc87d7b`。该图记录 640×360 逻辑目标下的
620×250 星球视口、顶部紧凑页签、PixelLab 64px biome field、七个 authored landmark、未知雾区、
路线详情与缩放控件。

> ## AN-1 索引（2026-08-02，HEAD `862ed21`）：本文件有 7 处描述说了图里没有的话
>
> 全部订正就地写在各节，**原文一律保留**。逐张的判定与依据在 `reports/an1_below_the_fold_the_text_kept_talking.md`。
> **7 处里 6 处是同一个形状**（引用了一句被折叠线切掉的按钮文案），**另 4 处是「唯一/全部」那类
> 量词在 X1 把武学区搬上折叠线之后变假**（同一张图可以既有 α 又有 β，故按「件」计 7）：
>
> | 留档 | 类型 | 那句话 |
> |---|---|---|
> | `r2_world_exposure_thunder.png` | α | 「配上 步龟软甲 …词条 …→避雷罡气」（**AK1 已订正**，本索引只是收进表里） |
> | `x3_world_unscathed_one_medicine.png` | α | 「`参悟 吸魂掌谱` 那颗按钮**亮着**」 |
> | `z4_world_equip_price.png` | α | 「老铁剑 · 攻 24→32 · 速 14→13 · 词条 背水」+ 整个「护身：」组 |
> | `z4_world_equip_downgrade.png` | α | 「配上 流风刀 · 属性不变」「配上 老铁剑 · **攻 38→32**」= **这条配方要证的那句话** |
> | `x3_world_spent_one_medicine.png` | α+β | hp 行原文已陈旧；「**唯独**服用可按」在图里假（勉强起身也亮着） |
> | `x6_world_collapsed_can_rally.png` | β | 「整屏唯一按得动的按钮」在图里假（`改练 …（在练）` 亮着） |
> | `world_decisions.gif` 帧 0/1/2/5/6 | α+β | 四处引用了折叠线以下的行装按钮；两处量词在图里假 |
>
> **核干净的 5 件**（描述与画面逐句对得上）：`x3_world_fresh_no_medicine` ·
> `x3_world_waste_23` · `q4_world_boss_weakness` · `w3_world_two_roads_apart` ·
> `ak1_world_swap_costs_a_perk`。`battle.gif` / `pursuit.gif` **本文件从没写过它们的画面内容**，
> 故无可证伪 —— 但 `pursuit.gif` 另有一条账，见文末 AN-1 一节。

> **为什么要有这份文件**：截图是本项目的阶段性产出之一，但在 2026-07-29 之前，
> **没有任何一处记着某张图是怎么产出来的**。X3 改了世界屏的气血行之后我想重产旧图，
> 才发现十张世界屏截图的命令行全部只存在于早已滚出上下文的对话里 —— 于是它们既不能
> 更新，也无法证伪。**一张不能复现的截图，作为证据的价值等于零。**
>
> 同源教训见 skeleton_lab/CLAUDE.md 的 D3 条目：*任何「留档/对比」类工具，只要它自己
> 拼一份给产品代码看的输入，就会分叉*。这里是它的下一步：**产物本身也要能被重放**。

## 约定

- 所有命令**从仓库根目录**跑，`--out` 用绝对路径（`$PWD/reports/shots/<名>.png`）。
- 截图**不加 `--headless`**（需要真 framebuffer），故要显示器、不是跨机 golden、无头 CI 跑不了。
- **文件名必须描述图里实际有什么**，不是我本来想截什么。X3 那张最初叫
  `x3_world_medicine_waste.png`，而图里 hp=0、浪费恒为 0 —— **名字撒谎了**，已改。
- 新增截图 = 在本文件加一行配方。**没有配方的截图视为不可信证据。**
- 🔴 **「文件名必须描述图里实际有什么」这条，从 AN1 起覆盖整行 —— 名字、"图里是什么"那一列、
  以及后文任何引用这张图的句子**（2026-08-02）。AK1 在 R2 那一行上抓到第一处；AN1 逐张核完
  11 张世界屏 + `world_decisions.gif` 的 7 帧，**一共 7 件留档写着图里其实没有的句子**
  （逐条订正见下方各节的 🔴 框，原文一律保留存证）。**病灶不是笔误，是同一个**：
  写描述的人**描述的是自己摆出来的那个状态，而不是画面里实际有的东西** —— 而世界屏的折叠线
  （y=332）以下**从来拍不到**，于是那两者相差整整一屏。
  → **可执行的对策**（AN1 落地）：`shot_runner` 有了 `--scroll-to <按钮文案前缀>`，
  它把命中的那颗按钮**滚进画面**再截，并把**机器读出来的那一行文案与它的 y 区间印在 stdout 上**。
  写描述时抄那一行，别抄自己的意图。
- **`reports/demo/` 的演示 gif 也归本文件记账**（W1-gif 追加）：它们的配方此前**只活在
  `tools/make_demo_gif.py` 的 `DEMOS` 字典里**，而那份字典与仓库里那几张 gif 之间没有任何一处
  连着 —— 外部审阅 E3 抓到的正是这个（配方写 36 帧、gif 是 32 帧）。见文末「演示 gif」一节。

## 已知限制（配方写不出来的那些状态）

- **`--owned` 对同一件物品去重**（`shot_runner.gd` 里写着「同一件给两次会变成持有 2 件，
  那不是本参数的语义」）。于是 **X3 新加的存量显示 `×N` 只能截到 `×1`** ——
  截图工具在设计上摆不出它的主用例。
  - **W1-gif 追加**：`--steps` 也没解除这一条（它的动词里没有「捡到一件」）。连带后果是
    **那支 `world_decisions.gif` 讲不出「浪费 M」** —— `waste > 0` 要求气血距上限小于一瓶的回血量，
    而稳定到达那个区间的方式是「先喝一瓶把血顶到接近满」，那需要行囊里有两瓶。
    三个候选解法与它们各自的代价记在 skeleton_lab/STATUS.md「下次建议」0-W1gif 第 1 条。
    （**单张截图仍然截得出浪费**：`x3_world_waste_23.png` 那条配方就是，靠的是那一场恰好剩 113/120。）
> # 🔴 下面这一条整个是错的，同日由 X4 推翻。保留原文存证。
>
> ~~**「轻伤」这一档目前截不出来**。`--after-battle` 只能真打一场，而实测三场
> （见下表）结果是 `0/120 · 120/120 · 120/120`。**「浪费 M」需要 hp ∈ [91,119]**，
> 当前内容似乎产不出那个区间 —— 这不是截图工具的缺陷，是**游戏本身的性质**
> （同 D-14：「打不过」与「这一局结束了」在结构上是同一个事件）。~~
>
> **错在哪**：那「三场」的 `--seed` **全都是 6**，而 `new_game(6)` 把首战种子也播成 6 ——
> **三场仗用的是同一颗骰子，只换对手。那不是三次抽样，是一次抽样的三个切面。**
>
> **更难堪的一层**：我把 `x3_world_spent_one_medicine.png` 的配方记成了
> `--after-battle enc.qinghe.jingang_trial`，**而我实际跑的是 `blackwind_patrol`**。
> 把我记下的那条配方原样重跑，出来的是 **`气血 113/120`**、屏上写着
> **`服用 回魄丹 ×1（回气血 30 · 浪费 23）`** —— **我亲手写在「这一档截不出来」下面的
> 那条命令，本身就截得出那一档。** 见新增的 `x3_world_waste_23.png`。
>
> **在一份开篇写着「一张不能复现的截图，作为证据的价值等于零」的文件里，
> 我记了一条产不出那张图的配方，还用它论证了一个假结论。**
> 这条纪律不是写给别人的 —— 写下它的同一次编辑里我自己就违反了它。
>
> **X4 的 2000 场实测**（5 个触发器 × 400 run seed，`reports/x4_waste_band_reachability.md`）：
>
> | | hp = 0 | hp ∈ [91,119] | hp = 120 | **其余 [1,90]** |
> |---|---|---|---|---|
> | 合计 | 47.15% | **3.75%** | 18.00% | **31.10%** |
>
> 5 个遭遇里 **4 个**产得出浪费带（6.25% / 3.25% / 0.75% / 8.50%），唯一 0 命中那格
> 按 rule of three 报 95% 上界 0.75%，**不写「不可能」**。
> **游戏不是双峰的**：近三分之一的战果落在「受伤但没死」，那正是我声称不存在的那一段。

---

## 演示 gif · `reports/demo/`（2026-07-30 起在此记账，HEAD `a22271d`）

四支都由 `tools/make_demo_gif.py` 产出（逐帧 producer → ffmpeg 两遍法 palettegen/paletteuse）。

### WORLD-MAP-V9 continuous capture

`reports/demo/world_map_v9_recording.mp4` 是 Godot Movie Maker 以固定 30 fps 连续记录的真实 world screen，非若干状态截图拼接。`world_map_visual_evidence_runner.gd` 依次展示天下视图、清河区域聚焦、近景 zoom/pan、进入 52,18 atomic sub-map、跨格平移、返回世界与镜头复位。驱动只调用公开表现方法，不写存档或 canonical state。

```powershell
Godot_v4.6.2-stable_win64_console.exe --path godot --write-movie reports/raw/world_map_v9/frame.png --fixed-fps 30 -s res://labs/skeleton_lab/world_map_visual_evidence_runner.gd
```

发布 MP4 将连续 PNG/WAV 帧编码为 H.264 High + AAC，保留原始 1280×720、30 fps 与 20 秒时长；`reports/demo/world_map_v9_recording.json` 记录帧数、编码、时间线和文件哈希，`reports/shots/world_map_v9_recording_contact_sheet.png` 给出十个时间点的目视审查面。

Markdown 使用 `reports/demo/world_map_v9_recording.gif`（960×540、8 fps、160 帧）；它由上述连续 MP4 转码，内容时间线相同。

### FULL-GAMEPLAY-V1 continuous showcase

`reports/demo/full_gameplay_v1.{mp4,gif}` 是 68 秒连续运行的当前竖切总览：菜单、新游戏、清河镇街道与江湖册、战斗与结果、回镇、签名镇门出口、旅途、天下/区域镜头、atomic tile 下潜、武学/行装/事务页、破庙、柳溪镇到达与江湖册。持久变化全部经过 `SkeletonMain` 原运行时入口并写入隔离的 `user://visual_evidence/full_gameplay_v1`；镇门/镜头/页签的 presentation seek 只缩短录制等待，清单逐项披露。

```powershell
Godot_v4.6.2-stable_win64_console.exe --path godot --write-movie reports/raw/full_gameplay_v1/frame.png --fixed-fps 30 -s res://labs/skeleton_lab/full_gameplay_visual_evidence_runner.gd
```

MP4 保留 1280×720、30 fps、2040 帧与音轨；Markdown GIF 为 800×450、6 fps、408 帧。精确时间线、运行时交易、presentation seek 和 SHA-256 位于 `reports/demo/full_gameplay_v1.json`，16 点目视审查面位于 `reports/shots/full_gameplay_v1_contact_sheet.png`。
**复算命令只带 `--demo <名>`**，故帧率/帧数/种子/步骤**全部写死在 `DEMOS` 字典里** ——
任何只存在于命令行的参数都会让「复算」复算出另一张 gif。

| 文件 | 帧数 / fps / 体积 | 命令 |
|---|---|---|
| `battle.gif` | 32 帧 / 6 fps / 38 KB | `python tools/make_demo_gif.py --demo battle` |
| `pursuit.gif` | 24 帧 / 6 fps / ~~41 KB~~ → **42 KB**（AQ-1 重产，见文末） | `python tools/make_demo_gif.py --demo pursuit` |
| `world_decisions.gif` | **21 帧**（7 个状态 × hold 3）/ **2 fps** / ~~122 KB~~ → **111 KB**（Q-2 重产） | `python tools/make_demo_gif.py --demo world_decisions --verify` |
| `m6a_liquidation.gif` | **30 帧** / **4 fps** / **104 KB**；原始 640×360、发布 1280×720 最近邻 | `python tools/make_demo_gif.py --demo m6a_liquidation --verify` |

### SE2-PORT-VIS · `m6a_liquidation.gif` 与四态参照（2026-08-12）

GIF 在同一 Godot 进程里挂载真实 `SkeletonMain`：先展示黑风寨山脚与生存状态，给“隐蔽出手”按钮真实焦点，
用 `ui_accept` 按下，再展示正常重绘回顶，最后滚到 `钱 0→1 · 罪值 20 · 热度 500` 回执。
`--verify` 用互相隔离的 frame/save 目录双跑，30 张原始帧与结构摘要逐位一致；它还要求重载 StateHash 等于提交后 StateHash、RNG cursor 不变。

四张静态参照的精确命令（PowerShell，从仓库根目录运行，**不加** `--headless`）：

```powershell
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case enabled  --out "$PWD/reports/shots/se2_m6a_enabled.png"
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case hp0     --out "$PWD/reports/shots/se2_m6a_hp0.png"
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case equipped --out "$PWD/reports/shots/se2_m6a_equipped.png"
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case receipt  --out "$PWD/reports/shots/se2_m6a_receipt.png"
```

诚实边界：四态的地点/持有/HP 前提经 canonical Reducer/ledger helper 注入；GIF 的按钮输入、Main executor、
九腿原子提交、持久化、重绘与重载才是 production E2E。成交后的屏会正常回顶，结尾滚到 receipt 是证据镜头摆位，
不冒充产品自动滚动；HP0 静态图证明“力竭，无法出手”的玩家文案，不单独冒充气血数值截图。

`--verify` 会把整条流水线跑两遍、逐帧比 sha256。三支的读数（本机 2026-07-30）：
`world_decisions` = **逐帧字节一致，~~`sha256=d68e826b339a8a16…`~~ → 现为 `1a5e0e0636d8b4e7…`**
（⚠ **`d68e826b…` 已是陈旧事实**：P2 `272cede` 给世界屏邻接按钮加了回顾文案而没重产 gif，
指纹从那天起就对不上；账补在文末「Q-2」一节，那里同时写着「这一次变的不是 Q-2 改的东西」的实测依据。
指纹史：`55261a45…` 初版 → `edbc9e3d…` V2 → `d68e826b…` S1/S2 后 → `1a5e0e06…` Q-2）；`battle` 重跑后与仓库里那张
**逐字节相同**（`ed40cdac802abec8…`，`git status` 不显示它被改动 —— 这一条是本次改了共用流水线之后的回归证据）。

### `world_decisions.gif` 里发生了什么（**七个状态，每一帧变的那一行都是上一颗按钮的价签**）

| 帧 | 按下的按钮（`--steps` 的第 N 项） | 屏上随之改写的那一行 |
|---|---|---|
| 0 | （还没按）| 清河镇 · 第 0 天 · `气血 120/120 · 伤药 1`；主手空，两把兵器的价签**并排**：`配上 流风刀（主手） · 攻 24→38 · 速 14→15` / `配上 老铁剑（主手） · 攻 24→32 · 速 14→13`。挑战按钮灰着（强敌在破庙） |
| 1 | `equip:item.weapon.old_iron_sword` | `行装：主手 老铁剑`；**流风刀那行的价签被改写**成 `攻 32→38 · 速 13→15`，并多出 `卸下 老铁剑 · 攻 32→24 · 速 13→14` |
| 2 | `equip:item.weapon.liufeng_dao` | `行装：主手 流风刀`；**老铁剑那行现在写 `攻 38→32 · 速 15→13`** —— 同一把剑，空槽时是「攻 24→32」。**写「攻 +8」在这一屏上就是假话**，而按钮**照常可按**（屏不替他排序） |
| 3 | `travel:tile.qinghe.bamboo_road` | `第 2 天 · 所在：竹林道（明知）`；三个新去处各带匪患读数：`破庙（粗知 · 匪患稀少）` / `废弃镖局（粗知 · 匪患常有）` / `清河镇（明知 · 匪患 0%）` |
| 4 | `travel:tile.qinghe.ruined_temple` | `第 4 天 · 所在：破庙`；**`强敌：破庙·金刚尊者 · 就在此地`，挑战按钮第一次亮**；而另一个去处写着 `黑风寨山脚（粗知 · 匪患猖獗）` |
| 5 | `travel:tile.qinghe.blackwind_foothill` | 明知猖獗还是去了 → `第 7 天 · 气血 0/120（力竭，无法行动 · 服药或勉强起身方可再行） · 伤药 1`。**出行/搜刮/挑战全灰，只剩两颗亮着的按钮、两个价钱**：`服用 回魄丹 ×1（回气血 30）` 与 `勉强起身（气血上限永久折损 24 · 尚可起身 4 次）` |
| 6 | `rally` | 留着那瓶药，付永久上限站起来：`第 7 天 · 气血 1/96（重伤） · 旧伤 24 · 再败必添旧伤 24（少一次起身） · 伤药 1`。**分母从 120 变成 96**，按钮全部恢复可按 |

**它为什么算「玩家在做决定」而不是「界面在滚动」**：第 2 帧与第 1 帧的差别不是排版，是**同一颗按钮
的价签因为上一步而改写**；第 5 帧是全屏唯一一次「两个价钱并列、屏拒绝替他排序」；第 6 帧是那次
选择的收据，而且**代价印在他下一次做出行决定时必然会读的那一行上**。

> 🔴 **AN-1 订正（2026-08-02）：上面这张表有四行引用了帧里没有的东西，而它们恰好是这支 gif
> 全部叙事重量所在的那几句。** 逐帧核的是 `reports/raw/demo_world_decisions/_s00N.png`
> ——**它们的 mtime 与仓库里那支 gif 逐秒相同，即这支 gif 的原件本身**，不是重跑出来的近似物。
>
> | 帧 | 表里写着 | 帧里实际最后一行可读内容 | 判 |
> |---|---|---|---|
> | 0 | 「两把兵器的价签**并排**」+ `配上 老铁剑（主手） · 攻 24→32 · 速 14→13` | `配上 流风刀 · 攻 24→38 · 速 14→15`（只有一颗） | **老铁剑那颗被折叠线切了** |
> | 1 | 「**流风刀那行的价签被改写**成 `攻 32→38 · 速 13→15`」 | `卸下 老铁剑（主手） · … · 失去词条 背水` | **流风刀那一行不在帧里** |
> | 2 | 「**老铁剑那行现在写 `攻 38→32 · 速 15→13`**」 | `卸下 流风刀（主手） · 攻 38→24 · 速 15→14` | **老铁剑那一行不在帧里** |
> | 5 | 「只剩**两颗**亮着的按钮、**两个价钱**」+ `服用 回魄丹 ×1（回气血 30）` | `卸下 流风刀（主手） …`（半行，被裁） | **服用那颗不在帧里**；且 `改练 通用·拳掌刀飞刀（在练）` 与那颗 `卸下` 都亮着 ⇒「两颗」也不成立 |
> | 6 | 「按钮**全部**恢复可按」 | —— | `挑战 破庙·金刚尊者` 仍灰（boss 不在脚下），故「全部」不成立 |
>
> ⇒ **那句「第 2 帧与第 1 帧的差别……是同一颗按钮的价签因为上一步而改写」，在可见像素里不成立**：
> 两帧之间变的是 `行装：` 汇总行与那颗**卸下**按钮（老铁剑 → 流风刀，**两颗不同的按钮**），
> 而被改写的那颗「配上」在两帧里都在折叠线以下。
> **这不是说这支 gif 拍错了 —— 它拍的状态全对**；说的是**描述它的人写的是自己按下的那串按钮，
> 不是画面里看得见的那几行**。第 3、4 帧逐句核过，**是对的**。
> （`改练` 那颗按钮从不因力竭而 disabled，判据在 `world_screen.gd:847-851`：
> **只有未解锁的 build 才 `disabled = true`**。故「唯一/全部」这类量词在 X1 把武学区搬到
> 折叠线以上之后就变假了 —— 而没有任何一道门盯着一句散文。）

**它不是实机录屏**（诚实记账）：`travel:` 那一步在运行时会**经过战斗屏**
（`_on_move_requested` → `_enter_world_battle` → `goto(BATTLE)`），gif 里下一帧直接是打完的世界屏。
那一场是真打的（同一份 `report`、同一条 `BattleSim.resolve`），但这支 gif 是
**「玩家按下的按钮序列在世界屏上的收据」，不是他看到的画面序列**。

⚠️ **第 5、6 帧的内容依赖 `--seed 6` 这一条真实世界线**：三次 `travel` 的遭遇掷骰与那一场仗的结果
全由它决定。**内容侧改动可能让第 5 帧不再倒地**，届时这支 gif 讲的故事会静默变成另一个 ——
今天**没有门盯着这件事**（见 skeleton_lab/STATUS.md「下次建议」0-W1gif 第 2 条）。

✅ **那处预告的漂移已经兑现并重产过一次，账记在这里。** W1 交回时预告：并行棒给老铁剑加了
`grant_status_ids` 之后，每一帧的「配上 老铁剑」按钮会多一截。**实际发生的比预告更多** ——
V2（`583ea95`）把按钮改成了按槽分组 + 去掉重复槽名 + 显示词条得失，于是**七帧里有四帧的
行装区整段变了**。已按 W1 留的判据重跑（约 40 秒），新指纹 `edbc9e3d933f53a9…`，体积 109→113 KB。
**这一次「配方能复算出仓库里那张 gif」是被验证过的，不是被假定的** —— 而这份文件开篇写的就是这件事。

---

## Q-2 · 战后留档第一次含战利品；顺带抓到一条已经陈旧了一棒的指纹（2026-07-31，HEAD `6e09f3d`）

**本棒把 `shot_runner.after_battle` 接上了 Q-1 的战后搜身**（打赢一场出行遭遇 → 掷既有掉表 → 进行囊）。
在此之前，`--after-battle` 截出来的**行囊比真实游戏少一份战利品**，而图看着毫无异常。

### 哪几张变了 —— 这是量出来的，不是推的

判据用的是 **state 指纹**（`StateHash.of(context_for(...)["state"])`），不是 PNG 字节：
同一支探针在 `6e09f3d` 与本棒上各跑一次，覆盖本文件**全部 8 条会产生 state 的配方 + 那支 gif 的全部 7 帧**
（menu 那两张无 state，不入表）。**15 个指纹里只有 1 个变了：**

| 留档 | state 指纹 | 判 |
|---|---|---|
| `x3_world_unscathed_one_medicine` | `7031d9ea…`（bag=1）→ **`b76cb590…`（bag=2）** | **本棒改的** |
| 其余 7 条配方 + gif 全部 7 帧 | **逐位未变** | 本棒没碰 |

**为什么只有一张**：战利品只在**打赢**且**该 `enc.*` 登记在 `BATTLE_SPOILS` 里**时才掉。
四条 `--after-battle` 配方里，`blackwind_patrol` 那两张是**打输**（hp 0）、`jingang_trial` 那张是
**boss（刻意不登记**，理由见 `SkeletonGameState.BATTLE_SPOILS` 纪律 ①），
只有 `temple_scavenger` 那张是「赢了 + 登记了」。
**那支 gif 更彻底**：seed 6 那条线上唯一打起来的一场（第 5 帧，黑风寨山脚）是**输的**，
前两次 travel 根本没撞上遭遇 —— 于是 `loot` 流一次都没被查询，**7 帧一个指纹都没动**。

### `x3_world_unscathed_one_medicine` 现在是什么样（重产，见下表）

`行囊：2 件`，而多出来的那一件让**「参悟」区第一次因为一场仗而长出一颗可按的按钮**：`参悟 吸魂掌谱`
（`loot.qinghe.temple_relic` 掉的秘籍）。**这一张现在是 Q-1 那条通道唯一的静态图证**：
打赢一个杂兵 → 从他身上搜出一本秘籍 → 屏上当场多一件能做的事。

> 🔴 **AN-1 订正（2026-08-02）：`参悟 吸魂掌谱` 那颗按钮不在那张 PNG 里。**
> 逐像素看过原图：最后一行可读内容是被裁掉一半的 `参悟：已习得 0 门`，
> **「参悟」区的按钮整个在折叠线（y=332）以下**。`行囊：2 件` 那一句**在图里**，是对的。
> ⇒ 上面那句「**这一张现在是 Q-1 那条通道唯一的静态图证**」**当时就是假的** ——
> 它证得了「行囊多了一件」，证不了「屏上当场多一件能做的事」，而后者才是那句话的重量。
> **今天那半句有图了**：见文末 AN-1 的 `an1_world_looted_manual_can_be_learned.png`
> （同一条配方 + `--scroll-to "参悟 吸魂掌谱"`）。**本节原文不改，留存证。**

### ⚠ 另外四张世界屏留档的字节也变了，而**那不是本棒干的**

`x3_world_fresh_no_medicine` / `x3_world_spent_one_medicine` / `x3_world_waste_23` /
`x6_world_collapsed_can_rally` 四张的 **state 指纹逐位未变**（上表），但重跑它们自己的配方产出的 PNG
**与仓库里那四张字节不同**。归因是确定的：

- **不可能是本棒**：`x3_world_fresh_no_medicine` 的配方里**根本没有 `--after-battle`**，
  而本棒只改了那条路径；它照样变了。
- **是 P2（`272cede`）**：`git log -S "未曾交手"` 只命中它一条。P2 给邻接按钮加了回顾文案
  （`竹林道（粗知 · 匪患常有 · **未曾交手**）` / 打过之后是 `未逢一胜`），于是**每一张世界屏留档都多了一段字**。
  **P2 那一棒没有重产任何留档，也没有动本文件。**
- 同机重跑两遍逐字节相同（`c0592fc3…` ×2），**故渲染层今天是确定的，变的是内容**。

**四张已一并重产**（本棒顺手做的，不是本棒造成的），逐张肉眼核过：四条配方的图里说的那句话
**今天全都还成立**（113/120 那张仍写着「浪费 23」；力竭那两张的按钮分档仍是 X6 定的那两档）。

> **这条记账本身就是本文件开篇那句话的又一次兑现，而这次它抓到的是自己**：
> `world_decisions.gif` 那条「指纹仍是 `d68e826b…`」的记录，从 P2 落地那天起就是**陈旧事实** ——
> 它写在 R1+R2 那一节里，写下它的时候是真的，一棒之后就不是了，而**没有任何一道门盯着这件事**
> （skeleton_lab/STATUS.md「下次建议」0-W1gif 第 2 条预告的正是这个，今天它兑现了）。

| 文件 | 图里是什么 | 命令 |
|---|---|---|
| `x3_world_unscathed_one_medicine.png` | **打完杂兵毫发无伤，而这一次他身上有东西。** `第 0 天 · 气血 120/120 · 伤药 1`、`行囊：2 件`；服用按钮仍在但 disabled、写着「（气血已满）」（X3 那条断言不变）；**新的是「参悟」区**：`参悟 吸魂掌谱` 那颗按钮**亮着** —— 那本秘籍是这一场从 `loot.qinghe.temple_relic` 掉出来的，Q-2 之前这一屏写的是「行囊中无待参悟的秘籍」。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-battle enc.qinghe.temple_scavenger --owned item.consumable.huipo_dan --out $PWD/reports/shots/x3_world_unscathed_one_medicine.png` |

> 🔴 **AQ-1 订正（2026-08-02）：下面这条「回归证据」从 `246f68f`（Y2，2026-08-01 09:13）起就是陈旧事实。**
> 那条命令今天重跑，**24 帧 0 帧相同**（不是首尾两帧，是全部 24 帧；逐帧读数见文末 AQ-1）。
> 写下它的时候是真的，**一天之后就不是了** —— 与本节自己刚抓到的那件事（`world_decisions` 的
> `d68e826b…` 从 P2 起陈旧）**是同一个形状，只是这一次轮到了这一节自己写下的那句话**。
> **本节原文不改，留存证。**

**回归证据**：`python tools/make_demo_gif.py --demo pursuit --verify` 重跑后**与仓库里那张逐字节相同**
（`git status` 不显示它被改动，帧指纹 `64523763fa097de4…`）。这一支走的正是本棒改过签名的那条
`--world-encounter` 装配路径，且它的 enc（六扇门追捕）**刻意不在 `BATTLE_SPOILS` 里** ——
故「改了共用注入链、没碰不该碰的东西」这件事是量过的，不是假定的。

**演示 gif 的指纹史续一行**（`--verify` 本机跑过，逐帧字节一致）：
`55261a45…` 初版 → `edbc9e3d…` V2 → `d68e826b…` S1/S2 后 → **`1a5e0e06…` 本次（122 → 111 KB）**。
**这一次变的原因不是 Q-2**（7 帧 state 指纹逐位未变，实测），**是 P2 的那段回顾文案** ——
换句话说，仓库里那支 gif 从 `272cede` 起就已经与它自己的配方对不上，本棒重产它只是把账补上。

---

## Q3+Q4 · charter 四个动作第一次同屏（2026-07-31，HEAD `d834f9b`）

| 文件 | 图里是什么 | 命令 |
|---|---|---|
| `q4_world_boss_weakness.png` | **站在破庙那一屏，六棒的东西全在折叠线以上**：`此地：这里搜出来的，石佛崖打赢也掉 · 3 套武学要参悟的秘籍，就出在此地`（Q3，**每一句都是屏从数据推出来的**）· 三个邻居各带 `未曾交手`（P2 的回顾式战绩，两种「零」是两句不同的话）· `石佛崖`（P1 新增的格）· **`强敌身上：金刚不坏（罩门畏雷） 畏雷 -100% · 你这一套打不打得出雷，此处不知`**（Q4）· 紧接着就是`挑战 破庙·金刚尊者`。→ **charter 验收句的四个动作第一次落在同一屏**：找线索（秘籍出在此地）· 刷地点（就地搜刮）· 换 build（武学区）· 逃课（boss 怕雷）。⚠️ 那半句「**此处不知**」是刻意的诚实边界：屏知道 boss 怕雷，**不知道你那套 build 打不打得出雷** —— 那一半撞在 `LoadoutDef` 那堵墙上，外部评审裁决未回，**没有绕过**。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-move tile.qinghe.ruined_temple --out $PWD/reports/shots/q4_world_boss_weakness.png` |

gif 指纹史续行：`1a5e0e06…` → **`a9aa3616…`**（111 → 133 KB，`--verify` 逐帧字节一致）——
Q3 的「此地」行与 P2 的战绩行都进了帧。**这是第五次重产，触发是 Q3+Q4 改了屏上的字**
（EXEC_PLAN 那条 checklist 的第一次主动应用，不是事后被别人查出来的）。

---

## Y1 · 那个要求第一次有了地址（2026-08-01，HEAD `736d80e` 之后）

**这一棒零新增截图，十张世界屏重跑 + 那支 gif 重产**，因为「武学」那一行末尾多了一截：

```
武学：通用·拳掌刀飞刀 · 那几本秘籍出在 破庙（路上 4 天），那儿的收获里 30% 是你缺的
```

**这一格最该看的两张，而第二张最该看的地方是它没变**：
- `x3_world_fresh_no_medicine.png`（新游戏第 0 天）：**charter 那句话的三个动词第一次在同一屏上各有一个地址** ——
  `强敌：破庙·金刚尊者 · 在 破庙`（打谁）→ 新的这一行（去哪刷、几天、几成）→
  四颗候选按钮（换哪一套）。**三者全部在折叠线以上**（X1 把武学区搬上来是这一行能存在的前提）。
  ⚠️ 顺带请注意：**这一屏上「破庙」这两个字在 Y1 之前就已经印了两次**（`%BossLabel` 无条件印）——
  本行连接的是屏上已经有的两样东西，**不是揭一张新地图**。
- `q4_world_boss_weakness.png`（第 4 天站在破庙）：**它的 sha 一位没变**（`3cd3030e…` → `3cd3030e…`）。
  **那正是本棒设计的那条让位规则的像素级证据**：脚下这一格就是出处时，本行整截闭嘴，
  由 Q-3 的 `此地：… 3 套武学要参悟的秘籍，就出在此地` 说话。
  「两行恰有一处开口」这条性质在 `test_world_screen.test_exactly_one_line_tells_the_player_where_the_manuals_are`
  里是一条会红的门，而这张没变的图是它的另一半证据。

**十张世界屏指纹**（`--screen world` 全体；battle/menu 那几张本棒一个字节没动，未重跑）：
`x3_world_fresh_no_medicine` `c9a92e5d…`→**`7d261cf1…`** ·
`x3_world_spent_one_medicine` `8ac4294b…`→**`06c71ce1…`** ·
`x3_world_unscathed_one_medicine` `b7b2cb7a…`→**`3a55d4d4…`** ·
`x3_world_waste_23` `9bebe989…`→**`f519f7de…`** ·
`x6_world_collapsed_can_rally` `738fd1b0…`→**`1985412c…`** ·
`q4_world_boss_weakness` `3cd3030e…`→**`3cd3030e…`（逐字节不变，见上）** ·
`r2_world_exposure_thunder` `70d78f15…`→**`994ea9b5…`** ·
`z4_world_equip_price` `81f9d1fc…`→**`9d5280a4…`** ·
`z4_world_equip_downgrade` `06f7a55f…`→**`4ed91d0d…`** ·
`w3_world_two_roads_apart` `d0ad6033…`→**`1240cb35…`**。
**十张的分辨率全部仍是 1280×720**（D2 那条「载体先钉稳」——重产后逐张读 PNG 头核过，不是靠印象）。

**gif 指纹史续行（两个数各自标名）**：
逐帧 `2c9b600b…` → **`dd358bb71f30bfb8…`**（`--verify` 逐帧字节一致，7/7）·
文件 `91d5e3ed…` → **`89756b091e0939950d42f68a0fae4ba1497de997dfdcfdcb1e09adedea530653`**
（**149 523 B / 21 帧**，此前 142 694 B / 21 帧；命令 `python tools/make_demo_gif.py --demo world_decisions --verify`）。
体积涨 6 829 B 而帧数一位没变 —— 每一帧都多了一行字，属正常。

**⚠️ 一条 owns 边界的自报**：`reports/demo/**` **不在本棒的 owns 清单里**（清单写的是 `reports/y1_*.md` 与
`reports/shots/**`），而棒书又明写「gif 指纹两个数都写并各自标名」。我判断后者是意图、前者是清单的疏漏，
故重产了 `world_decisions.gif` 并在此报备。**`tools/**` 一个字节没动**（`git status --porcelain tools/` 为空；
`make_demo_gif.py` 只是被**运行**，没有被**修改**）。

**本格没做的一件事，照实记（与 X1 那条同一件，未变）**：`world_decisions.gif` 的七个状态里
仍然**没有一步是「改练」**（动词表是「挑兵器 → 出门 → 倒地 → 起身」）。加那一步要改
`tools/make_demo_gif.py` 的 `DEMOS`，而 `tools/**` 本棒零字节。

---

## X1 · 「换一套 build」第一次真的够得着（2026-08-01，HEAD `3e8ed5e` 之后）

**这一棒零新增截图，但十张世界屏 + 那支 gif 全部重产**，因为 `%Box` 的区块顺序换了一次：
「武学」三节点从下半段第 9 位搬到**上半段末位**（`BossFight` 与 `EquipTitle` 之间）。

**为什么必须重产（而不是「顺序变了但像素没变」）**：这一区**此前只在玩家什么都还没做的那一屏可见** ——
实测行囊里只要有 **1 件**可装备的东西，四颗候选按钮就全部掉到折叠线（y=332）以下；
而新玩家第一颗按得动的按钮（清河镇「就地搜刮」）掉的 `loot.qinghe.market_common`
**保底给一件 `item.weapon.old_iron_sword`（可装备）**。故这十张里有八张原本一颗武学按钮都拍不到。

**这一格最该看的两张**：
- `x3_world_fresh_no_medicine.png`（新游戏第 0 天）：**四颗候选按钮第一次整齐地出现在留档里**，
  三颗灰着写「（需参悟 腐骨掌谱 / 雷音拳谱 / 寒潭掌谱）」——**「第 0 天只有一套能练」这件事
  第一次是玩家看得见的事实，而不是只写在 `BUILD_UNLOCK_SKILL` 的注释里。**
- `q4_world_boss_weakness.png`（第 4 天站在破庙）：charter 那句话现在**一屏读得完、一次不用滚**：
  `此地：… 3 套武学要参悟的秘籍，就出在此地` → `强敌身上：金刚不坏（罩门畏雷） 畏雷 -100%` →
  `挑战 破庙·金刚尊者` → `武学：… 元素一击·奔雷破罡（需参悟 雷音拳谱）`。
  ⚠️ 这张图**不是本棒新加的信息**（那四句话分别是 Q-3 / Q-4 / S-3 / G-1 早就写好的），
  变的只是**最后一句从滚动区外面挪进了视野**。

**十张世界屏指纹**（`--screen world` 全体；battle/menu 那几张本棒一个字节没动，未重跑）：
`x3_world_fresh_no_medicine` `bb540a20…`→**`c9a92e5d…`** ·
`x3_world_spent_one_medicine` `1c3b4a83…`→**`8ac4294b…`** ·
`x3_world_unscathed_one_medicine` `90af377e…`→**`b7b2cb7a…`** ·
`x3_world_waste_23` `e76efe9e…`→**`9bebe989…`** ·
`x6_world_collapsed_can_rally` `7745d313…`→**`738fd1b0…`** ·
`q4_world_boss_weakness` `133597c3…`→**`3cd3030e…`** ·
`r2_world_exposure_thunder` `d2043d78…`→**`70d78f15…`** ·
`z4_world_equip_price` `bfe8d096…`→**`81f9d1fc…`** ·
`z4_world_equip_downgrade` `d42b15ee…`→**`06f7a55f…`** ·
`w3_world_two_roads_apart` `a8d8ad74…`→**`d0ad6033…`**。
**十张的分辨率全部仍是 1280×720**（D2 那条「载体先钉稳」——重产前后逐张核过）。

**gif 指纹史续行（照 W3 立的规矩，两个数各自标名）**：
逐帧 `ea10d97a…` → **`2c9b600b…`**（`--verify` 逐帧字节一致）·
文件 `fbd01f4d…` → **`91d5e3ed…`**（142 694 B / 21 帧，命令 `python tools/make_demo_gif.py --demo world_decisions --verify`）。
⚠️ **文件体积从 145 280 B 掉到 142 694 B 而帧数一位没变**：这是 gif 调色板/行程压缩对
「同一屏内容换了位置」的正常反应，不是掉了帧 —— `--verify` 那一行印的 7/7 是它的证据。

**本格没做的一件事（照实记）**：`world_decisions.gif` 的七个状态里**没有一步是「改练」** ——
它的动词表是「挑兵器 → 出门 → 倒地 → 起身」。也就是说这支 gif 现在**拍得到武学区，
但仍然讲不出「换一套 build」这个动作**。加那一步要给 `make_demo_gif.py` 的 `DEMOS` 加动词，
而 `tools/**` 本棒零字节（第八轮判据 ④），故没做。

---

## W3 · 内力供给进屏 —— 判据 ③ 的验收面（2026-08-01，HEAD `dd918b0` 之后）

| 文件 | 图里是什么 | 命令 |
|---|---|---|
| `w3_world_two_roads_apart.png` | **外部评审判据 ③ 的验收面**：站在竹林道那个路口，三条路各自说出自己的内力供给 —— 破庙 `你+6 敌+2~6` / 废弃镖局 `你+0~6 敌+0~5` / 清河镇整格不印（那条路上没人拦你）。**「这两种处境」第一次在交战前于屏上可区分。** ⚠️ 刻意不写成「难度：难」——那条断供对速杀 build 几乎没变（80.47→80.24），对锁场流是天翻地覆，**一个难度标签会把这个差别抹平**。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-move tile.qinghe.bamboo_road --out $PWD/reports/shots/w3_world_two_roads_apart.png` |

**九张世界屏全部重产**（这一棒改的是邻接按钮上的字，而「可去之处」恒在折叠线以上 → 每一张
`--screen world` 都改了像素）：`x3_world_fresh_no_medicine` `c0592fc3…`→`bb540a20…` ·
`x3_world_spent_one_medicine` `c42d29bb…`→`1c3b4a83…` · `x3_world_unscathed_one_medicine`
`9f56e7e0…`→`90af377e…` · `x3_world_waste_23` `831b8fb8…`→`e76efe9e…` ·
`x6_world_collapsed_can_rally` `e020a70a…`→`7745d313…` · `q4_world_boss_weakness`
`0de5f983…`→`133597c3…` · `r2_world_exposure_thunder` `ec71b76a…`→`d2043d78…` ·
`z4_world_equip_price` `8e15ee74…`→`bfe8d096…` · `z4_world_equip_downgrade` `bcd879b0…`→`d42b15ee…`。
新增 `w3_world_two_roads_apart.png` = `a8d8ad74…`。

gif 指纹史续行：`a9aa3616…` → **`ea10d97a…`**（`--verify` 逐帧字节一致；145 280 B / 21 帧）。

### ⚠️ 从这一格起，指纹**两个数都写**，因为这里刚发生过一次量纲错

W3 交回时报警说「**Q-2 之后有一棒改了进屏的字却没续指纹史**」——理由是仓库里那支 gif 的
sha 是 `1269621e…`，而本文件记的最后一个是 `1a5e0e06…`。**核完是假警报，而假在量纲**：

> **上面这一整串（`55261a45…` / `edbc9e3d…` / `d68e826b…` / `1a5e0e06…` / `a9aa3616…`）
> 全部是 `--verify` 的「逐帧字节」sha，不是 gif 文件本身的 sha。**
> `1269621e…` 是 `556e001` 那次提交进来的**文件** sha。**拿文件 sha 比帧 sha，两个数当然对不上。**

**指纹史没有断档，一格都没少。** 值得注意的是 W3 自己报本次结果时是给了两个数的
（逐帧 `ea10d97a…` / 文件 `fbd01f4d…`），**它知道有两种，只是核历史时跨了种类** ——
这正是本仓记了多次的「量纲错」：**一个台账答不了另一个渠道的问题。**

→ **对策不是提醒自己小心，是让这一行本身没法再犯**：
从这一格起每次续行**必须同时写「逐帧 sha」与「文件 sha」并各自标名**。
本次：逐帧 **`ea10d97a…`** · 文件 **`fbd01f4d…`**（145 280 B / 21 帧）。
补记前一格（`556e001`，从 git 实测反查）：文件 **`1269621e…`**，逐帧即 `a9aa3616…`。

---

## R1+R2 · 出发前那一刻，取舍第一次完整可读（2026-07-31，HEAD `50a497e`）

| 文件 | 图里是什么 | 命令 |
|---|---|---|
| `r2_world_exposure_thunder.png` | **一屏上叠着五棒的东西。** ① R2 的敞口行 `身上：金刚不坏（罩门畏雷） 畏雷 -100%` 坐在「所在」与「可去之处」**之间** —— 折叠线以上，**正是决定去哪的那一刻**（且那一行**一个地名都不提**：屏知道你带着罩门，不知道哪一格会打它）。② 取舍完整可读：`卸下 玄武重甲 · 防 26→12 · 速 10→14 · **失去词条 金刚不坏（罩门畏雷）**` / `配上 步龟软甲 · 防 26→20 · 速 10→14 · 闪 8→6 · **词条 金刚不坏（罩门畏雷）→避雷罡气**` —— **换步龟软甲要付 6 点防、2 点闪，换来的是把罩门变成抗性**，那正是 R1 量出破庙那格 Δ(A−B) = **−64.66/−59.37** 的来源。③ S1 那句「速：差 1 点可能什么都不改……屏上定不了价」也在。④ V2 的按槽分组 + 词条得失。⑤ Z4 的属性价签。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --equip item.armor.xuanwu_zhongjia --owned item.armor.bugui_ruanjia --out $PWD/reports/shots/r2_world_exposure_thunder.png` |

⚠️ **`world_decisions.gif` 这一轮逐字节未变，而那是真的、不是没重跑**（`--verify` 跑过，
指纹仍是 `d68e826b339a8a16…`）—— **这句话当时是真的，一棒之后（P2 `272cede`）就不是了，
而本文件在那之后又躺了一棒才被 Q-2 发现；今天的指纹见文末 Q-2 一节。**
R1 给破庙的 `encounter_tables` 从 1 条加到 2 条，
但 `pick_weighted` 只在「这一步撞不撞得上」那次掷骰通过之后才被调用，
**seed 6 那一步没撞上 → 池子大小根本没被查询 → 世界流游标不动**。
**代价是：这支 gif 展示不了 R1/R2 的任何东西。** 扩它要动 `tools/make_demo_gif.py` 的 `DEMOS`，
而**第八轮评审的判据 ④ 明令该范围内 `tools/**` 零新增** —— 在裁决回来之前不碰，
故本轮的阶段性产出走截图这条路。

---

## Z4 · 装备的代价写在按下之前（2026-07-30，HEAD `261dbd5`）

| 文件 | 图里是什么 | 命令 |
|---|---|---|
| `z4_world_equip_price.png` | **S1（`32c34e9`）之后又重产一次。** 现在行装汇总行下**多一句关于屏自己的话**：`速：差 1 点可能什么都不改，也可能改掉谁先动手 —— 撞上谁才知道，屏上定不了价` —— 它坐在三颗装备按钮之上，**玩家读到 `速 14→13` 之前先读到它**。（S1 实测那一行的真上界 602px / 可用 628px，**余量 26px = 2 个汉字**，所以这句话加不进按钮，只能加在别处。）以下是 V2 那次的描述，仍然成立： 现在是**按槽分组 + 槽名只在组标题出现一次 + 词条**：`主手：` → `配上 流风刀 · 攻 24→38 · 速 14→15` / `配上 老铁剑 · 攻 24→32 · 速 14→13 · **词条 背水**`；`护身：` → `配上 轻竹甲 · 防 12→15 · 速 14→15`。**这一屏的取舍第一次是可读的**：流风刀攻更高**且更快**，老铁剑更低更慢**但带一条词条**——而 W2 实测词条通道比 `attack` 那一维大一个量级（中位 −13.25pp vs `attack +8` 的 −0.75pp）。玩家读得出这是个真取舍，不是「哪个数字大」。（Z4 那版三行全带「（槽）」、无词条、无分组。） | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --owned item.weapon.old_iron_sword,item.weapon.liufeng_dao,item.armor.qingzhu_jia --out $PWD/reports/shots/z4_world_equip_price.png` |
| `z4_world_equip_downgrade.png` | **Z4 那条正确性论证的实证**。主手已挂流风刀时：`卸下 流风刀（主手） · 攻 38→24 · 速 15→14` / `配上 流风刀（主手） · **属性不变**` / `配上 老铁剑（主手） · **攻 38→32** · 速 15→13`。**同一把老铁剑，空槽时是「攻 24→32」，这里是「攻 38→32」——写「攻+8」在这一屏上就是假话，而换装恰恰是玩家最需要这个数的时刻。** 重复配同一件写「属性不变」，不编一个假差值。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --equip item.weapon.liufeng_dao --owned item.weapon.old_iron_sword --out $PWD/reports/shots/z4_world_equip_downgrade.png` |

> 🔴 **AN-1 订正（2026-08-02）：上面两行各有一半不在图里，而 `z4_world_equip_downgrade`
> 那一行是本文件最彻底的一处 —— 它整条配方要证的那句话就不在它自己的图里。**
>
> | 图 | 描述里列的 | **图里实际有的最后一行** | 不在图里的 |
> |---|---|---|---|
> | `z4_world_equip_price.png` | 三颗按钮 + 两个组标题 | `主手：` → `配上 流风刀 · 攻 24→38 · 速 14→15` | `配上 老铁剑 · … · 词条 背水` · **整个「护身：」组**（轻竹甲那颗） |
> | `z4_world_equip_downgrade.png` | 三行（卸下 / 属性不变 / **攻 38→32**） | `卸下 流风刀（主手） · 攻 38→24 · 速 15→14`，其下只剩组标题 `主手：` | `配上 流风刀 · 属性不变` · **`配上 老铁剑 · 攻 38→32 · 速 15→13 · 词条 背水`** |
>
> ⇒ 「**同一把老铁剑，空槽时是「攻 24→32」，这里是「攻 38→32」**」这句 Z4 整条论证的落点，
> **在它自己那张图里一个字都没有**。顺带：真正那颗按钮上还多一截 `· 词条 背水`，
> 描述里也没有（V2 之后加的，描述停在 Z4 那版）。
> **今天它有图了**：文末 AN-1 的 `an1_world_same_sword_reads_38_to_32.png`
> —— 同一条配方 + `--scroll-to "配上 老铁剑"`，三行第一次同时在画面里。**本节原文不改。**

两条配方都是产出那两张图的命令本身。⚠️ 物品 ID 别凭中文名猜：老铁剑是 **`item.weapon.old_iron_sword`**
（不是 `lao_tie_jian`——我第一次就是这么拼错的，`shot_runner` 当场 fail-loud 且报了「不在物品目录」）。
权威清单：`grep -rho '"id"[[:space:]]*:[[:space:]]*"item\.[^"]*"' godot/labs/loot_lab/data/items/*.json`。

---

## X6 · 「勉强起身」那一屏（2026-07-30，HEAD `932e52a`）

| 文件 | 图里是什么 | 命令 |
|---|---|---|
| `x6_world_collapsed_can_rally.png` | 倒下且**行囊无药**那一屏。气血行 = `0/120（力竭，无法行动 · **唯有勉强起身**） · 无伤药` —— 那是 X6 新拆出来的第四档 `hp_spent_rally_only`，**在 X6 之前这一屏会说「死局」，那是假话**。按钮 `勉强起身（气血上限永久折损 24 · 尚可起身 4 次）` 在折叠线以上、紧跟第一行，且是**整屏唯一按得动的按钮**（竹林道 / 就地搜刮 / 挑战金刚尊者全 disabled）——X6 那句「排到折叠线以下等于让玩家滚动去找他唯一能做的事」在这张图上是自明的。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-battle enc.qinghe.blackwind_patrol --out $PWD/reports/shots/x6_world_collapsed_can_rally.png` |

> 🔴 **AN-1 订正（2026-08-02）：「整屏唯一按得动的按钮」在今天这张图里是假的。**
> 那三颗（竹林道 / 就地搜刮 / 挑战）确实全灰 —— 但**同一张图里 `改练 通用·拳掌刀飞刀（在练）`
> 亮着**，`返回` 也一直可按。判据不是眼力：`world_screen.gd:847-851` —— **build 按钮只在
> 「未解锁」时 `disabled`，从不因力竭而灰**。
> ⚠️ **写下那句话的时候它多半是真的**：X6 是 2026-07-30，而 **X1（2026-08-01）才把「武学」区
> 从下半段搬到折叠线以上**，此后这张图重产过两次（X1、Y1）。
> ⇒ **这一处不是笔误，是「一句散文与一张会被重产的图之间没有任何门」** ——
> 图变了，描述留在原地，而九道门一道都看不见。**本节原文不改，留存证。**

**这条配方是产出那张图的命令本身，不是事后回忆的** —— 前一节那个红框记的就是我上一次凭回忆写配方的代价。
（选 `blackwind_patrol` 的理由与 X3 那张相同：X4 实测这一格 400 seed 里 **99.75% 都是 0 血**，
所以它是这一格的典型结果、不是罕见结果。**但仍然只是一个 seed 的一个切面，不说明任何分布。**）

**截不出来的那一档（诚实记账）**：`can_rally == false`（上限已折到 floor 24、按钮变灰写「起不来了」）
需要连续起身 4 次，而 `shot_runner` 没有注入「已起身 N 次」的参数。要留那张图得先给它加一个注入参数，
且按 skeleton_lab/CLAUDE.md 的纪律，注入必须走真实结算入口（`SkeletonGameState.rally` → `Reducer`），**不许手搓 state**。

---

## X3 · 世界屏「存量 / 浪费」四张（2026-07-29，HEAD d85a7dc；配方于 `ec1c348` 订正）

> ⚠️ **下表四条命令的 `--seed` 都是 6，它们不是四次独立抽样。** 它们是同一局的四个切面，
> 用途是**展示 UI 的四种文案分支**，**不能用来说明任何分布**。
> 要谈分布只能看 `reports/x4_waste_band_reachability.md` 的 2000 场。
> 这行警告就是上面那个红框的直接产物。

| 文件 | 图里是什么 | 命令 |
|---|---|---|
| `x3_world_fresh_no_medicine.png` | 新游戏第 0 天，`第 0 天 · 气血 120/120 · **无伤药**`。**这是 X3 那第三处落点唯一还来得及起作用的时刻** —— 折叠线以上、出门之前。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --out $PWD/reports/shots/x3_world_fresh_no_medicine.png` |
| `x3_world_spent_one_medicine.png` | 打完**黑风寨巡逻队**力竭：`气血 0/120（力竭，无法行动 · 服药方可再行） · 伤药 1`，四组按钮 disabled，**唯独「服用 回魄丹 ×1（回气血 30）」可按** —— 那是 D-13 定的唯一出路。（X4 实测这一格 400 seed 里 **99.75% 都是 0 血**，故这张图是那一格的典型结果而非罕见结果。） | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-battle enc.qinghe.blackwind_patrol --owned item.consumable.huipo_dan --out $PWD/reports/shots/x3_world_spent_one_medicine.png`<br>⚠️ **`ec1c348` 订正**：原记为 `jingang_trial`，是错的（那条产出的是下面那张 113/120）。 |
| `x3_world_waste_23.png` | **X3 那半个功能唯一的实证**：打完金刚尊者剩 `气血 113/120`，按钮写着 **`服用 回魄丹 ×1（回气血 30 · 浪费 23）`** —— 缺口 7，一整瓶下去扔掉 23。**这张图的存在本身就是上面那个红框的证据。** | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-battle enc.qinghe.jingang_trial --owned item.consumable.huipo_dan --out $PWD/reports/shots/x3_world_waste_23.png` |
| `x3_world_unscathed_one_medicine.png` | ⚠ **本行已不完整，Q-2 又给它加了一段（战利品 → 「参悟」区多一颗亮着的按钮），见文末 Q-2 一节。** 打完杂兵**毫发无伤**：`气血 120/120 · 伤药 1`，服用按钮仍在但 disabled、写着「（气血已满）」。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-battle enc.qinghe.temple_scavenger --owned item.consumable.huipo_dan --out $PWD/reports/shots/x3_world_unscathed_one_medicine.png` |

> 🔴 **AN-1 订正（2026-08-02）：`x3_world_spent_one_medicine` 那一行有两处与今天的图对不上。**
> ① 它引的气血行是 `0/120（力竭，无法行动 · **服药方可再行**）`，
> **而图里写的是 `服药或勉强起身方可再行`** —— X6 拆出第四档之后改的，这一行没跟着改。
> ② 「四组按钮 disabled，**唯独**「服用 回魄丹 ×1（回气血 30）」可按」：
> **图里 `勉强起身（气血上限永久折损 24 · 尚可起身 4 次）` 就在第二行，亮着**，
> 而 `改练 …（在练）` 也亮着 ⇒「唯独」不成立。**「那是 D-13 定的唯一出路」同样已被 X6 推翻。**
> （同 X6 那一节的红框：**同一个病 —— 图重产过，描述留在原地。**）**原文不改，留存证。**

~~**这三张并排看是一条独立证据**：换掉的只有 `--after-battle` 那一个参数，
出来的 hp 是 **0 / 120 / 120**。~~ —— **这句话是整个错误的发源地。**
「换掉的只有一个参数」恰恰是问题所在：**其余参数全都没变，包括那颗骰子。**
四张图并排能说明的只有一件事：**同一局里换个对手，UI 会走到不同的文案分支。**
它一个字都说明不了「这个游戏的战果分布长什么样」。

（`escort_looter` 也试过，同样 120/120，因与「毫发无伤」那张在每个相关维度上一致而删除。
X4 实测这一格 400 seed 里 hp=120 只占 **1.25%** —— **我当时删掉的是一个罕见结果，
却以为自己删掉的是一份冗余证据。** 这是同一个错误的第三个面。）

---

## AK-1（2026-08-02，HEAD `e626d1c`）· **一张新图 + 一处订正：那句真话在图里，而按下它的那颗按钮从来不在**

**这一棒零重产**（没动 `.tscn` 的 `text`、没动 `SkeletonBattleLog` 的 const 表、没动任何进屏的字符串
—— 只改了注释与一道门的分母），故十张世界屏与三支 gif 的指纹**全部不动，未重跑**。
新增的这一张是 A 段的证据，不是重产。

| 文件 | 图里有什么 | 命令 |
|---|---|---|
| `ak1_world_swap_costs_a_perk.png` | **AJ2 那 19 次换装里最典型的一格，在折叠线以上的那一半。** 主手穿着老铁剑、行囊里躺着青锋软剑，屏最下面一行可读的按钮是 `卸下 老铁剑（主手） · 攻 32→24 · 速 13→14 · **失去词条 背水**` —— **「你要丢的是背水」这句话在第一屏上，完整、没被裁、没被折行。** ⚠️ **而它的另一半不在图里**：真正对应 AJ2 那一步（同槽换一件）的 `配上 青锋软剑 · 攻 32→34 · 速 13→14 · 闪 8→11 · 失去词条 背水` 落在 **y=354..374**，折叠线 y=332 ⇒ **至少低 22px**。这是**构造下界**（最省的行囊：身上一件、行囊一件），因为那颗按钮上面必然还压着一颗「卸下」+ 一行组标题 + 一颗幂等的「再配一次同一件」。`shot_runner.gd` **没有滚动/聚焦动词**（`STEP_ENTRIES` 八个动词全是结算动作），故**这颗按钮截不出来** —— 照实说，没去改那个工具（它不在 AK1 owns）。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --equip item.weapon.old_iron_sword --owned item.weapon.qingfeng_ruan_jian --out $PWD/reports/shots/ak1_world_swap_costs_a_perk.png` |

**指纹**：`f7aafec4a8b3c8bc564e548d729ee353738f401e4fcf75daf16fb2a248362963`（**1280×720 / 20 945 B**，
PNG 头实读，不是印象 —— D2 那条「载体先钉稳」）。

> 🔴 **订正 R2 那一行（本文件 `r2_world_exposure_thunder.png` 的描述）**：
> 它的 ② 列了两句，`卸下 玄武重甲 …失去词条 金刚不坏（罩门畏雷）` **在图里**，
> 而 `配上 步龟软甲 · 防 26→20 · 速 10→14 · 闪 8→6 · 词条 金刚不坏（罩门畏雷）→避雷罡气`
> **不在图里** —— 那张 PNG 最后一行可读内容就是那颗「卸下」，「护身：」组标题与它下面的
> 「配上」按钮全在折叠线以下、被裁在画面之外（逐像素看过原图）。
> **这一格的病灶不是写错了字，是「我描述的是我摆出来的那个状态，而不是画面里实际有的东西」** ——
> 与本文件开篇那条「文件名必须描述图里实际有什么，不是我本来想截什么」是同一条，
> 只不过这次发生在**描述**那一列而不是文件名上。**规则该覆盖整行，不只覆盖名字。**
> （不改 R2 那一行的原文，按本仓惯例留原文存证。）

---

## AN-1（2026-08-02，HEAD `862ed21`）· **折叠线以下第一次拍得到，而拍它之前先量出 7 处留档在说图里没有的话**

**这一棒零重产**（`.tscn` 的 `text`、`SkeletonBattleLog` 的 const 表、任何进屏的字符串，一个字节没动）。
**而「零重产」这次是量出来的，不是声明的**：把**既有 11 张世界屏的配方逐条重跑一遍**、
把 `world_decisions.gif` 的 **7 张原件帧**、`battle.gif` 与 `pursuit.gif` 的**首尾两拍**各重跑一遍，
逐个 sha256 比 —— 详见文末「本棒的复现读数」。

### 工具侧：`shot_runner` 有了 `--scroll-to <按钮/标签文案前缀>`

**为什么**：世界屏内容恒高于滚动区（新游戏 488px / 满目录 1204px，而滚动区只画 328px），
而 `shot_runner` 的八个动词（`STEP_ENTRIES`：equip / unequip / consume / learn / build / rally /
travel / battle）**全是结算动作，一个渲染侧动作都没有** ⇒ **折叠线（y=332）以下的东西一张都留不了档。**
上面那 7 处订正就是这条缺口的代价。

**它不是第 9 个 `--steps` 动词**（判据写在 `shot_runner.gd` 的类注释里）：`STEP_ENTRIES` 那张表的
全部合法性论证是「每一项右边都是一条落到 `Reducer.apply` 的运行时入口」，而滚动一个 state 字段都不写。

**三条纪律**（各有门钉着，红字与双分母在 `reports/an1_below_the_fold_the_text_kept_talking.md`）：
1. **目标唯一命中才截图** —— 0 个或 ≥2 个命中都 fail-loud、**退出码 4、不产图**；
2. **不许自己算滚到哪** —— 调的是 ScrollContainer 自己的 `ensure_control_visible`
   （`.tscn` 上那个 `follow_focus = true` 内部调的就是它），本文件零滚动算术；
3. **存盘前量一次落点** —— 目标没整个进画面就不产图，并把
   **机器读出来的那一行文案 + 它的 y 区间印在 stdout 上**。⭐ **写描述时抄那一行。**

**隐藏节点不是合法目标**（实跑第一版时抓到的洞）：`%Rally`「勉强起身」在没倒下的局面上
`visible = false` 而 `text` 一直在 —— 收了它就会滚到一个**画面上不存在的节点**上去，
产出的正是本节在订正的那种图。

### 新增三张（**每一张都是上面某一处订正的补图**，不是重产）

| 文件 | 图里是什么（**抄的是工具印出来的那一行**） | 命令 |
|---|---|---|
| `an1_world_swap_costs_a_perk_in_frame.png` | **AK1 报「截不出来」的那颗按钮，第一次在画面里**：`配上 青锋软剑 · 攻 32→34 · 速 13→14 · 闪 8→11 · 失去词条 背水`（工具实测 y=[312,332]，滚之前在 y=[354,374]）。同屏还有它上面那颗幂等的 `配上 老铁剑 · 属性不变` 与组标题 `主手：` —— AK1 论证的那个「至少低 22px」的结构（卸下 + 组标题 + 幂等那颗）在这张图里是自明的。⚠️ 与 `ak1_world_swap_costs_a_perk.png` **是同一个 state 的两个视口位置**（参数逐字相同，只多了 `--scroll-to`），故那一张仍然有效、未重产。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --equip item.weapon.old_iron_sword --owned item.weapon.qingfeng_ruan_jian --scroll-to "配上 青锋软剑" --out $PWD/reports/shots/an1_world_swap_costs_a_perk_in_frame.png` |
| `an1_world_looted_manual_can_be_learned.png` | **Q-2 那句「屏上当场多一件能做的事」的补图**：`参悟 吸魂掌谱` 那颗按钮亮着，就在 `参悟：已习得 0 门` 下面（y=[312,332]）。同屏可读的还有 `服用 回魄丹 ×1（气血已满）`（disabled）与 `行囊：2 件`。⇒ **打赢杂兵 → 从他身上搜出秘籍 → 屏上多一颗按得动的按钮**，这条 Q-1 通道第一次有静态图证。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --after-battle enc.qinghe.temple_scavenger --owned item.consumable.huipo_dan --scroll-to "参悟 吸魂掌谱" --out $PWD/reports/shots/an1_world_looted_manual_can_be_learned.png` |
| `an1_world_same_sword_reads_38_to_32.png` | **Z4 整条论证的补图，三行第一次同屏**：`卸下 流风刀（主手） · 攻 38→24 · 速 15→14` → `主手：` → `配上 流风刀 · 属性不变` → **`配上 老铁剑 · 攻 38→32 · 速 15→13 · 词条 背水`**（y=[312,332]）。**同一把老铁剑，空槽时是「攻 24→32」，这里是「攻 38→32」——「攻 +8」在这一屏上就是假话**，而这句话此前只存在于文字里。 | `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --equip item.weapon.liufeng_dao --owned item.weapon.old_iron_sword --scroll-to "配上 老铁剑" --out $PWD/reports/shots/an1_world_same_sword_reads_38_to_32.png` |

**指纹**（PNG 头实读，D2「载体先钉稳」）：
`an1_world_swap_costs_a_perk_in_frame` = `f4c2eb403d2bc58f690505e280931d34ad6e3312470c286a987737f2b719aa3e`（**1280×720 / 21 597 B**）·
`an1_world_looted_manual_can_be_learned` = `1df0c6baaf394b9779d989b422ea487664ced37a43a607bd84661f0417f2207c`（**1280×720 / 19 263 B**）·
`an1_world_same_sword_reads_38_to_32` = `f1d61c83bdfaf3a9b591f03ba6c43c8c8c69a071b677ca51ba0b7d29a220adb9`（**1280×720 / 21 027 B**）。

⭐ **这三条配方在 `test_shot_runner.gd` 里有一张同名的表**（`SCROLL_SHOTS`，逐字相同），
配三条断言：① 那个前缀今天**唯一**命中一个可见节点 · ② 那个节点上真的印着这张图要证的那句话 ·
③ **它今天真的在折叠线以下**（少了 ③，`--scroll-to` 什么都没做时这道门照样全绿）。
**这是本文件第一次有一句描述被一道会红的门钉着** —— 上面那 7 处订正之所以能存活到今天，
正是因为「描述」这一列从来没有过任何门。

### 本棒的复现读数（**「零重产」是量出来的**）

**11 张世界屏 PNG：逐条重跑自己的配方，11/11 与仓库里那张逐字节相同**
（`x3_world_fresh_no_medicine` / `x3_world_spent_one_medicine` / `x3_world_waste_23` /
`x3_world_unscathed_one_medicine` / `x6_world_collapsed_can_rally` / `q4_world_boss_weakness` /
`r2_world_exposure_thunder` / `z4_world_equip_price` / `z4_world_equip_downgrade` /
`w3_world_two_roads_apart` / `ak1_world_swap_costs_a_perk`）。
⇒ **既证了 `--scroll-to` 的默认路径一位都没动，也顺带证了这 11 张今天没有 P2 那种静默漂移。**

**三支 gif：比的是它们自己的原件帧**（`reports/raw/demo_*/_s%03d.png`，mtime 与各自的 gif 逐秒相同）：

| gif | 重跑了哪几帧 | 结果 |
|---|---|---|
| `world_decisions.gif` | **全部 7 帧**（`--steps` 那条链逐步重跑） | **7/7 逐字节相同** |
| `battle.gif` | 首尾两拍（`--beat 0` / `--beat 31`） | **2/2 逐字节相同** |
| `pursuit.gif` | 首尾两拍（`--beat 0` / `--beat 23`） | 🔴 **2/2 都不同 —— 而那不是本棒干的**（见下） |

> 🔴 **`pursuit.gif` 已经不能由它自己的配方复现，而这与 AN-1 无关（已定位）。**
> **归因是跑出来的，不是推的**：把 `shot_runner.gd` `git checkout` 回 HEAD 原版再跑同一条命令，
> 产出的 sha 与本棒改动后**逐位相同**（`47824f7b…`），两者都不等于仓库里那一帧（`b2e555a9…`）
> ⇒ **变的不是工具，是内容。**
> 画面差异逐行可读：今天的第 1 拍多出 `六扇门捕快 的「寻缝诀」发动（回合起）` +
> `中「甲隙」1 层 / 长驻`，伤害读数随之改（`命中 25 → 31` · `盾挡 25 → 30`）。
> `git log -S "寻缝诀"` **只命中一条**：**`246f68f`（Y2，2026-08-01 09:13，combat_lab）**，
> 而这支 gif 是 **2026-07-31 12:20** 产的 ⇒ **它从 Y2 落地那天起就与自己的配方对不上了。**
> **本棒没有重产它**：`reports/demo/**` 不在 AN-1 的 owns 里，而重产会改一个别人的产物、
> 且要跑 24 次 `shot_runner`。**这条账记在这里，修法留给持有 `reports/demo/**` 的那一棒。**
> （这是 Q-2 那条「指纹史会腐烂而没有门盯着」的第三次兑现，前两次是 P2 与 W3。）
>
> ✅ **AQ-1（同日）接了这条账**：已重产，**全部 24 帧逐帧核过（0/24 相同，不止首尾两拍）**，
> 归因由 worktree 二分独立坐实（`366464b` 4/4 相同 → `246f68f` 0/4，且 `246f68f` 那几帧与今天 HEAD 逐位相同）。
> 见文末 AQ-1 一节 —— 那里还记着一条 AN-1 与本节都没查到的事：**这支 gif 从来没装下它自己的末拍。**

---

## AQ-1（2026-08-02，HEAD `c99d298`）· **`pursuit.gif` 重产了；而全部 24 帧都不同，且那支 gif 从来没装下自己的结局**

**这一棒零新增截图、零 `reports/shots/*.png` 改动**，只重产了 `reports/demo/pursuit.gif` 一支。

### 一、三支 gif 今天各自能不能复现（**逐帧比，不是首尾两帧**）

| gif | 重跑了哪几帧 | 结果 |
|---|---|---|
| `battle.gif` | **全部 32 帧** | **32/32 逐字节相同**（AN-1 只核了首尾两拍，**全量核完结论不变**） |
| `world_decisions.gif` | **全部 7 帧**（在**净树 worktree** 跑，见下） | **7/7 逐字节相同** |
| `pursuit.gif` | **全部 24 帧** | 🔴 **0/24 相同** —— AN-1 报的「首尾 2/2 不同」是**整支都不同**，不是两端 |

⚠️ **`world_decisions` 那一行为什么必须在净树上量**：并行棒 AP1 当时正在主树上改
`world_screen.gd` / `main.gd` / `battle_log.gd`（未提交）。在主树上量到「7/7 相同」也说明不了问题 ——
**它可能是「没变」，也可能是「变了两次正好抵消」**。故这一行的读数来自一次性 `git worktree`（`c99d298`，
干净）。同理 `pursuit` 的 24 帧在净树上另跑了一遍：**与主树逐帧字节相同 ⇒ AP1 的未提交改动对
这两支 gif 是零影响，而这句话是量出来的，不是看 diff 推的。**

### 二、归因：**不是 `git log -S`，是一次二分**（AN-1 的结论成立，且比它报的更强）

同一条配方（`tools/make_demo_gif.py` 自 `366464b` 起零改动，`git diff --stat` 为空），
**只变一个自变量：godot 工程树**：

| 树 | `--beat 0 / 1 / 11 / 23` 与仓库原件比 |
|---|---|
| `366464b`（Y2 的父，2026-08-01 07:32） | **4/4 逐字节相同** |
| `246f68f`（Y2 本身） | **0/4 相同**，且那 4 帧与**今天 HEAD** 跑出来的**逐位相同** |

⇒ 两侧都对上了：**Y2 之前的树复现得出仓库里那支 gif，Y2 的树复现出的是今天这一支。**
它比 `git log -S` 强的地方在于**它同时排除了别的东西**：这中间还压着 **30 余次提交**，
其中 **7 次动过 `battle_log.gd`**（Q3 / Q4 / W1 / W3 / V1b / Y1 / AK1 / AM1）—— 
**那 7 次一个字节都没动过这支 gif**，而只看 `git log -S "寻缝诀"` 是看不出这一点的。

### 三、指纹（**两个数各自标名**，W3 立的规矩）

| | 仓库里那支（2026-07-31 12:20 产） | **本次重产** |
|---|---|---|
| **逐帧 sha**（`--verify` 的原件字节 digest） | `64523763fa097de48b44c9058b9fe92a3915dd273ace9377a9000d390e0bcbdd` | **`1fe56e4224423f0a34dd1307f78682d00789d0dec5e6ba881a567c4970288f49`** |
| **文件 sha**（`reports/demo/pursuit.gif`） | `9b6e7f1d5b0c1143b1b14e6a4888b7c27814fe936e58858c7293c02f0c3592a7` | **`0d23fbe7bc1d1c067b2cb94788608f17de7ebf221f447d22e860cb8909337f04`** |
| 体积 / 帧数 | 41 160 B / 24 帧 | **42 863 B / 24 帧**（帧数一位没变） |

命令：`python tools/make_demo_gif.py --demo pursuit --verify`（`--verify` 印 `逐帧字节一致 sha256=1fe56e42…`，
即上表那个数**在同一次运行里被独立复算过一遍**；本棒之前另有两次独立重跑得同一个数，共三次）。

**续行时中间隔着哪几次内容改动（AF2 那条）—— 这一次答案是「恰好一次」，而它是量出来的**：
`246f68f` 一次。上表二分的两侧各自对上，故这中间没有第二个改动源。
**`tools/**` 零字节**（`git status --porcelain tools/` 为空 —— 本棒**跑**了 `make_demo_gif.py`，没**改**它）。

### 四、⚠️ 重产之后它讲的还是不是原来那个故事：**结局一字未改，过程多了一条爬坡**

**下面每一行都抄自机器**（`SkeletonBattleLog.render_lines` 印出来的那一行），不是我从图上认出来的
—— 顺带一条实证：截图上 `六扇门追捕 · 三面围缉` 看着像有空格，**渲染出来的串里没有**（`六扇门追捕·三面围缉`）。

| | 仓库里那支 | 今天这一支 |
|---|---|---|
| 抬头 | `六扇门追捕·三面围缉` | **同** |
| 结果行 | `脱离 · 5 回合 · 我方 1/1 存活 · 敌方 2/3 存活` | **逐字相同** |
| 第 1 回合起手 | （无） | **`  六扇门捕快 的「寻缝诀」发动（回合起）` + `  六扇门捕快 中「甲隙」1 层 / 长驻`** |
| 捕快那记朴刀劈砍 | `命中 25` / `盾挡 25` | `命中 31` / `盾挡 30`（第 3 回合 `33`）—— 甲隙逐回合叠到 3 层 |

⇒ **结局那句话没变，故 README 两处的图注「六扇门追捕 · 脱离」/「Six Doors pursuit · escape」今天仍然为真**
（`README.md:29` / `:783`，本棒没改 README）。**变的是过程**：捕快多了一条穿甲爬坡。
**这也正是「只钉结果行的门会漏掉这次漂移」的原因**，见下。

### 五、🔴 **一条顺带查出来的：这支 gif 从来没装下自己的结局，而配方的注释把测量读错了一拍**

`tools/make_demo_gif.py` 的 `DEMOS["pursuit"]["beats"] = 24`，注释写着
「**24 = 这一场实际只有 24 拍（beat 0..23）**」，依据是 D-5 实测的
「`--beat 24/25/30/35` 四张 sha256 完全相同、`--beat 23` 不同」。

**那次测量是对的，从它推出来的那句话差一拍。** 判据在源码里：
`battle_screen._apply_beats_up_to` 是 `var last: int = mini(n, _beats.size() - 1)` ——
故「24/25/30/35 彼此相同、23 与它们不同」恰恰说明**末拍下标是 24**（`_beats.size() = 25`），
而不是 23。今日实测两侧都核过：

- 机器直读：`SkeletonBattleView.build_beats(...).size() = 25`，
  末拍 `beat 24 kind=escape text=脱 unit=player`；倒数第二拍 `beat 23 kind=turn text=第 5 回合`。
- 像素旁证：`--beat 23` 的图上 P1 头上**没有飘字**（`turn` 那一类 `_spawn_beat_float` 直接 return），
  `--beat 24` 的图上是一个绿色的 **`脱`**。
- **Y2 之前也是 25 拍**（worktree `366464b`：`--beat 23` ≠ `--beat 24` = `--beat 25` = `--beat 30`）
  ⇒ **不是 Y2 弄的，是一直如此。**

⇒ **这支 gif 的最后一帧是「第 5 回合」这个回合标记，而它整条配方的 `desc` 写的是
「出行触发 → 围捕 → **脱离**」—— 那一拍从来没进过 gif。**
**本棒没有修它**：改 `beats` 要动 `tools/**`，而本棒该范围零字节。判据与修法记在 `reports/aq1_*.md` 的「我认为该做的事」。
（结局那句话**仍在每一帧的抬头上**，故这不是「gif 说了谎」，是「它少了自己的那记落点」。）

### 六、这一节的句子第一次有门钉着

`test_shot_runner.gd` 新增 4 条（`PURSUIT_DEMO_ARGV` 那张表 + 四条断言），
钉的是**上面第四节表里那几行字**，而且钉的是 `render_lines` 印出来的串、不是配置里的 id
（实测：`context_for` 交给屏的那份 setup 里**根本没有 `xunfeng_jue`**，
敌方单位只有 `loadout_id: "npc.qinghe.six_doors_catcher"`，而那个 id 在 Y2 前后逐字未变
⇒ **钉 id 的门对这次漂移是全盲的**）。变异钉的双分母与红字在 `reports/aq1_*.md`。

---

## WORLD-MAP-LOD-V6（2026-09-19）

- `world_atomic_lod_v6.png`：`godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --frames 24 --out <absolute path>`。
- `world_qinghe_region_lod_v6.png`：同一产品屏进入地图页后按`清河`，等待布局稳定后截原生 1280×720 framebuffer。
- `world_cell_detail_lod_v6.png`：从上一状态连续按四次`+`进入地块详察，再截同一 framebuffer。

后三档是同一世界屏的镜头状态；不注入另一份 map context。三张用于开发期构图对照，不替代 HUMAN_ACCEPTANCE 或连续运行录像。

## WORLD-MAP-WOOD-V7（2026-09-19）

- `world_dark_cluster_v7.png`：`godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --frames 24 --out <absolute path>`。
- `world_dark_region_v7.png`：同一产品屏按`清河`后截原生 framebuffer。
- `world_dark_detail_v7.png`：从区域镜头连续按四次`+`后截原生 framebuffer。

三张用于核对单边六边网、深色地理梯度、都会与卫星聚落构图，以及 PixelLab 图标工具条。

## WORLD-MAP-MINIMAL-V8（2026-09-19）

- `world_minimal_fullscreen_v8.png`：`godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen world --seed 6 --frames 24 --out <absolute path>`，随后从同一产品屏截取原生 1280×720 framebuffer。

用于核对矩形全屏地图、无固定顶栏、右上角图标菜单、右下角镜头/返回图标、左下角小型日志框，以及 PixelLab V8 地理细节在 2× 显示下的清晰度。

## ATOMIC-ENCOUNTER-WILDERNESS-V2（2026-09-19）

- `encounter_bamboo_wilderness_v2.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_bamboo_wilderness_v2.png --seed 1707 --after-move tile.qinghe.bamboo_road --frames 20`
  - 1280×720 · 93,640 bytes · SHA-256 `78550A228358C116B9E684E9D4AA51EE75FB49F1AD32142257C0563BB08DB955`
- `encounter_ruined_temple_wilderness_v2.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_ruined_temple_wilderness_v2.png --seed 1707 --after-move tile.qinghe.bamboo_road --steps travel:tile.qinghe.ruined_temple --frames 20`
  - 1280×720 · 113,779 bytes · SHA-256 `83D2B44C9DD23FCFDF3CC6B8A189CC453EABD445990BAE8AA5E29AD6D74FF4DB`

V2 replaces the side-view scenic standard with four distinct PixelLab high top-down field maps. The acceptance frame checks dense irregular wilderness boundaries, walkable paths, buildings and debris, actors embedded at field scale, small spatial action markers, and reduced header/footer chrome. PixelLab job ids, seeds, source hashes and prompts are recorded beside the source art in `assets/encounter_tiles/PIXELLAB_PROVENANCE.md`.

## WALKABLE-ENCOUNTER-SITES-V3（2026-09-20）

- `encounter_bamboo_walkable_v3.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_bamboo_walkable_v3.png --seed 1707 --after-move tile.qinghe.bamboo_road --frames 20`
  - 1280×720 · 72,628 bytes · SHA-256 `3E6A0A7A2157CC07E309604C8746FC8ABB2436EDCB2140675EE19E9C196D076E`
- `encounter_bamboo_walkable_east_v3.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_bamboo_walkable_east_v3.png --seed 1707 --after-move tile.qinghe.bamboo_road --encounter-walk 330,0 --frames 20`
  - 1280×720 · 72,212 bytes · SHA-256 `0C4E57FA0DAC1A25BDC39FFC77CB5112EA5A40EFFFCBA3565125DFC892910390`

Both frames use the same canonical state and catalog template. The second invokes the product screen's swept movement seam, showing player displacement, clamped camera travel and the newly nearest hotspot; the tool does not inject a local coordinate into context or save data.

## 旧图（配方待补）

下列截图产于本文件之前，**命令行已丢失**。它们全部早于 X3，故世界屏那几张的气血行
**已经过时**（缺 `伤药 N` / `无伤药`）。补配方 + 重产是一件待办，不要直接引用它们
去说明当前 UI。

`menu_fresh` · `menu_with_save` · `pursuit_breakout` · `w1_breakout_partial_kill` ·
`w1_duel_rival_breakdown` · `w1_naive_lose_fast` · `world_full_loop` ·
`world_insight_after` · `world_insight_before` · `world_spent_dead_end` ·
`world_spent_with_medicine` · `world_wounded` · `wt7a_world_after_move` ·
`wt7a_world_start` · `wt7b_battle_bamboo_ambush` · `wt7b_battle_bamboo_ambush_beat40` ·
`wt7b_world_after_ambush_move` · `wt7b_world_start`

> ~~`world_wounded.png` 这个名字值得单独存疑：如果「轻伤」当前真的不可达（X4 在测），
> 那张图当初是怎么截出来的？~~ **问题已消解，因为它建立在那个被推翻的前提上。**
> 轻伤不但可达，而且是**最常见的一档**（[1,90] 占 31.10%）。这张图当初大概率就是正常截出来的。
>
> **留下的教训不在这张图上，在提问的方式上**：我从一个错误前提出发，去怀疑一份**没有问题的
> 历史证据**，并且已经准备好了两个解释（内容改过 / 手搓 state 遗留）。**假前提不只会产生错误
> 结论，它还会给正确的东西凭空制造嫌疑，而且解释总是现成的。**

### ⚠️ AP1 之后重产：`x3_world_waste_23.png`（2026-08-02，收口时由 orchestrator 跑）

AP1 给 `%BossLabel` 加了一格「曾放倒 N 人次」（`main.gd` +5 行可执行、零状态）。
它交回时**预测只有这一张会变，并把整张表标为「（未量）」**，同时点名这会变成
「一笔只靠报告传递的挂账」。**那笔账当场还了，不带进下一轮：**

> **`RECIPES.md` 里 14 条 `--screen world` 配方逐条重跑 → 只有这一张的字节变了。**
> 指纹 `f519f7de3e74ef89…` → **`ffd5b9826d182dc1…`**。

—— 这是 AN1 立的那条「**一切『某某没变』的说法都要写成『重跑那条产出它的命令，结果相同』**」
第一次被用在**预测**上：AP1 的预测逐张兑现，**而现在它是量出来的，不是预测的**。
- `encounter_bamboo_patrol_alert_v4.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_bamboo_patrol_alert_v4.png --seed 1707 --after-move tile.qinghe.bamboo_road --encounter-walk 150,-29 --encounter-patrol 3 --frames 20`
  - proves: the bamboo-road hostile has advanced along its authored patrol, its battle marker remains attached, and the player is inside the wider warning radius while still outside the explicit interaction radius. The red tint and concise warning are presentation feedback; no battle is started by the capture.

- `encounter_mass_grave_v5.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_mass_grave_v5.png --seed 2 --steps travel:tile.qinghe.bamboo_road,travel:tile.qinghe.abandoned_escort,travel:tile.qinghe.mass_grave --frames 20`
  - 1280×720; SHA-256 `2BF04E5F5E446748FFE4DE2AFFFB523C1320B5DC2BC8900A12FD185069B20FC5`. Proves the real three-leg travel path reaches the dedicated PixelLab mass-grave field with its authored actors, burial structures, investigation, resource, and battle markers.
- `encounter_stone_cliff_v5.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_stone_cliff_v5.png --seed 1707 --steps travel:tile.qinghe.bamboo_road,travel:tile.qinghe.ruined_temple,travel:tile.qinghe.stone_buddha_cliff --frames 20`
  - 1280×720; SHA-256 `AAE4784106C63F2FF8053E97EE9BE4DB7637707181F35FA7AE498B23979C0589`. Proves the real three-leg travel path reaches the dedicated PixelLab cliff-shrine terraces with the canonical stone-arhat actor and attached engagement marker.

- `encounter_mass_grave_v6.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_mass_grave_v6.png --seed 2 --steps travel:tile.qinghe.bamboo_road,travel:tile.qinghe.abandoned_escort,travel:tile.qinghe.mass_grave --frames 20`
  - 1280×720; SHA-256 `13230BE0B47A8BC5E0B7EEBB01BDF95646007ACF8C1450B02159E7ACFD521B42`. Proves the accepted 688×384 PixelLab Pro field renders its wet soil, timber, grave stone, directional light and readable shadow detail at native logical size with re-authored actors and hotspots.
- `encounter_stone_cliff_v6.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_stone_cliff_v6.png --seed 1707 --steps travel:tile.qinghe.bamboo_road,travel:tile.qinghe.ruined_temple,travel:tile.qinghe.stone_buddha_cliff --frames 20`
  - 1280×720; SHA-256 `6C79618526720429C18F5007A2C92700DFECBA55005436863D3A410CD0E88BC2`. Proves the accepted 688×384 PixelLab Pro field retains layered rock, roof tile, moonlight, lantern pools, occlusion and mist depth while the canonical encounter markers remain legible.

- `encounter_bamboo_v7.png` — seed 1707, steps `travel:tile.qinghe.bamboo_road`; SHA-256 `28411951814301A297202A6242031363E5ABBB06C60538EA5DF6C09A79FB5B52`. Proves filtered light, wet path detail, bamboo occlusion, hut materials and re-authored movement/awareness markers.
- `encounter_temple_v7.png` — seed 1707, steps `travel:tile.qinghe.bamboo_road,travel:tile.qinghe.ruined_temple`; SHA-256 `E92F08A19B209AA52CA6DE8A3E947D84F2619D7FB224C940567EE99DC078E887`. Proves carved stone, damaged roof, damp paving, brazier light and the open courtyard interaction layout.
- `encounter_bandit_camp_v7.png` — seed 2, `--after-move tile.qinghe.blackwind_foothill`; SHA-256 `CC3FCD14E55A969A1D0D075FF4F54076B7B91A838B1938F4A2BF7A997B9E3072`. Proves teal dusk, firelight, timber/thatch detail, palisade enclosure and both hostile patrols.
- `encounter_escort_yard_v7.png` — seed 2, steps `travel:tile.qinghe.bamboo_road,travel:tile.qinghe.abandoned_escort`; SHA-256 `7C43906CD77AF5EE3BDA4843C26E896B4D3FB18007259417868B8E6A4D680953`. Proves wet masonry, roof/timber detail, cart debris, readable ambient shadow and the canonical loot/battle markers.

- `encounter_bamboo_wilderness_south_v11.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_bamboo_wilderness_south_v11.png --seed 1707 --after-move tile.qinghe.bamboo_road --encounter-walk 0,360 --frames 20`
  - 1280×720; SHA-256 `734D09C5FD437064903B7110C16E33F46EA4F311F3C4B82101135B389A35052B`. Proves the player can leave the native landmark district and travel through the larger 2048×1152 region. The frame shows native 64px PixelLab terrain transitions, the road approach, reusable bamboo/woodland/rock/farmstead biome layers, camera follow, and unchanged compact HUD.

- `encounter_bamboo_outer_biome_v12.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_bamboo_outer_biome_v12.png --seed 1707 --after-move tile.qinghe.bamboo_road --encounter-walk 0,360 --encounter-patrol 4 --frames 20`
  - 1280×720; SHA-256 `59841EB16EBE48390C40B65AC3FC9EE5D3F665E03D62C0A861B20549570CE92F`. Shows the bamboo-pass profile outside the landmark district: native continuous road cells, dense PixelLab bamboo edges, farmstead fringe, a region-space forage marker, and the roaming wilderness patrol after deterministic advancement.
- `encounter_temple_outer_biome_v12.png`
  - command: `godot --path godot -s res://labs/skeleton_lab/shot_runner.gd -- --screen encounter_tile --out <absolute path>/encounter_temple_outer_biome_v12.png --seed 1707 --after-move tile.qinghe.bamboo_road --steps travel:tile.qinghe.ruined_temple --encounter-walk 0,360 --encounter-patrol 4 --frames 20`
  - 1280×720; SHA-256 `B095250E9E1DECAA4C39C794EE87778EA48F49B51EB0B1D3D2743EF191FA50CE`. Shows that the ruined-temple wood is a separate composition: its road is west of the landmark axis, broad PixelLab woodland canopies dominate the abandoned temple fields, and the outer hostile/action pair remains spatial and explicit.
