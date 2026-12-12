# Agent 探针 v1 — 探针不是玩家（diagnostic-only）

> **一句话定位：本协议跑的是「诊断探针（probe）」，不是「玩家（player）」——它产出的一切素材
> 都是契约意义上的 diagnostic（[`docs/design/PLAYABLE_SLICE_V1.md`](../design/PLAYABLE_SLICE_V1.md)
> line 73–74），永不计入真人门的 0/3（line 82）。** 真人门（3 名独立真人、≥2 在 15 分钟内无帮助
> 通关并答对四问，line 82–84）到今天仍是全项目唯一没跨过的门，且按定义只能靠真人跨。
> 本协议做的是它前面那件省钱的事：**用便宜的探针预过滤迷失点，让稀缺的真人不浪费在还没修的坑上。**

## ① 定位与名分

- 探针 = 一个对本仓**零先验**的 fresh-context agent 进程（构造见 ③），靠截图玩真实 Godot 窗口。
- 契约 line 82 原文：「fresh-context agent 只能证明"按屏可操作"，不得冒充真人。」本协议全盘接受
  这个边界：探针素材一律标 `diagnostic`（文件名与抬头都带），永不冒充 authentic run（line 72–74）。
- **为什么值得跑**：契约 line 83–84 规定「同一迷失点被两人撞上 → 阻断放行 → 先修再重测」——一轮
  真人报废的代价是重新招募三人。真人是稀缺资源；连 3/3 探针都撞的迷失点，先修掉再花真人。
- 本协议**不改动契约任何判据**；与 [`docs/playtest/HUMAN_GATE_KIT_V1.md`](HUMAN_GATE_KIT_V1.md)
  （下称 KIT）同构：探针数据用 KIT 观察表 B/C 区的同一里程碑与表式，使其与未来真人数据可比。

## ② 证据方向性表（探针证据单向有效）

| 探针结果 | 证据力 | 依据 |
|---|---|---|
| 卡住 / 迷失 / 走不通 | **强证据**：屏上信息不足或操作链断裂（判读前先过 ⑥ 的感知假迷失点核对）。先修（只准动三屏信息层级，line 88–90），再花真人 | line 83–84 的迷失点阻断规则 |
| 走通了 | 仅对**可操作性**有效（契约 line 82 承认的那件事）；对**可理解性无效**——agent 比人耐心、读得快、先验强 | line 82 |
| 答对四问 | 仅 diagnostic 参考；**永不**构成「答对四问」的门证据 | line 54–57 只对真人计分，line 82 |

一句话记法：**探针的失败可信，探针的成功不可信（只信到"按屏可操作"为止）。**

## ③ 「盲」的构造：双档载具与审计（可机械核验，不是口头承诺）

### 3.1 探针的输入只有三样，一字不多

1. 逐字说明卡（契约 line 16–18 那段，与 KIT ⭐ 区完全同文，不改一字）；
2. 行动语法说明（④ 的 JSON 格式）；
3. 本步截图 PNG 的文件路径。**探针唯一允许的工具调用 = Read 这些 PNG。**

### 3.2 载具 A 档（真盲 · 首选）：独立 `claude -p` CLI 进程，cwd = 会话 scratchpad

**为什么不能用本 session 的 subagent 当首选**（这是本协议对抗核验抓到的致命洞）：harness 会把仓库
CLAUDE.md 与 gitStatus **自动注入 subagent 的 system prompt**——lab 名、屏文件名、`npc.qinghe.lin_wan`
这类带地名的 ID 示例全在里面。这不是 tool_use，工具白名单永远抓不到；「盲」在出生那一刻已破。

A 档绕开注入源头：探针 = 一次独立的 `claude -p` 调用，**cwd 指向 scratchpad**（非 repo、非 git 目录
→ 无仓库 CLAUDE.md、无 gitStatus 注入；用户级 `~/.claude/CLAUDE.md` 经查不存在，跑前须复查）。
多步续接用 `--resume <session-id>`。**前置条件**：本机需一次性安装 claude CLI（2026-08-06 实测未装；
安装属系统变更，须用户批准后执行）。

### 3.3 载具 B 档（降级 · 污染记录在案）：session subagent

CLI 装不了时可用 B 档，但必须：① 把 harness 实际注入的内容**逐字存入该场审计文件**（污染是记录
在案的，不是被否认的）；② 结论降级——B 档探针已知「这是像素武侠 RPG、存在犯罪/追捕/loot/boss 概念、
清河是个地名」，故其**可理解性类迷失点结论降一级**（它撞不上的坑真人仍可能撞）；**可操作性结论不受
影响**（按钮在哪、链断没断，与先验无关）。

### 3.4 审计（每场探针跑完必做；三条都可写成命令）

1. **PNG manifest**：编排者每发一张图就追加一行到该场的 `probe<n>_png_manifest.txt`（scratchpad）。
2. **工具白名单**：从探针 transcript（A 档：`~/.claude/projects/<cwd 对应目录>/<session>.jsonl`；
   B 档：subagent 的 output JSONL）抽出全部 `tool_use` 的 name+input，逐行与 manifest 比对——
   白名单 = `Read` 且路径 ∈ manifest。多一个工具、多一条路径 → **该场作废**，如实记录，不得静默重跑充数。
3. **编排者消息面**：transcript 中全部编排者→探针消息必须 ∈ {说明卡逐字, 固定回执模板 + PNG 路径,
   ④4.3 的四个粗体问句}。**多一个字即该场作废**——编排者读过全仓，其每条消息都受 KIT 主持人铁律约束
   （契约 line 20 的四项禁令：地名 / 正确 build / 掉落出处 / 按钮位置；加路线优劣，契约 line 31 经 KIT 铁律）。
   固定回执模板全文：**「你的动作已执行，这是新截图：<路径>」**——不是建议，是审计判据。

## ④ 驱动 runbook（零 repo 代码，全部驱动件活在 session scratchpad）

### 4.1 存档轮转——每场一轮，移开不删除

游戏用 `user://saves` 存档（`godot/labs/skeleton_lab/main.gd` 的 `DEFAULT_SAVE_DIR`）；`user://`
在 Windows 落到 `%APPDATA%/Godot/app_userdata/<project_name>/`。本仓 `godot/project.godot` 的
`config/name="Jianghu"`，文件名出自 `godot/core/save_manager.gd`（`save.json` / `save.1.json` /
`save.2.json` 三代轮转 + 临时 `save.tmp.json`）：

```
%APPDATA%\Godot\app_userdata\Jianghu\saves\
```

**每场探针会自己落盘存档**，所以备份必须按场轮转，不能只在首尾各做一次（否则探针 2 的首屏
带着探针 1 的存档，且收尾还原会因目标已存在而失败）：

```powershell
# 第 0 场（跑任何探针之前）：把真实存档移开
Move-Item "$env:APPDATA\Godot\app_userdata\Jianghu\saves" "$env:APPDATA\Godot\app_userdata\Jianghu\saves.probe_backup"
# 每场探针 n 结束、下一场开始前：把这场产出的存档归档为素材（它也是 diagnostic raw 的一部分）
Move-Item "$env:APPDATA\Godot\app_userdata\Jianghu\saves" "$env:APPDATA\Godot\app_userdata\Jianghu\saves.probe$n`_artifacts"
# 全部跑完（确认游戏已关闭）：还原真实存档
Move-Item "$env:APPDATA\Godot\app_userdata\Jianghu\saves.probe_backup" "$env:APPDATA\Godot\app_userdata\Jianghu\saves"
```

某场探针没落盘（`saves` 不存在）则中间那条跳过。**禁止 Remove-Item。**

### 4.2 驱动循环（真实 Godot 窗口 + computer-use）

1. 启动真实窗口（契约 line 22–24 的唯一入口）：`godot --path godot`。
   **窗口实际是 1280×720**（`project.godot` 的 `window_width/height_override`，viewport 640×360 的
   2 倍整数缩放）——截图与坐标都以真实窗口为准。
2. 编排者截图**游戏窗口纯客户区**（不含标题栏）→ 存 PNG 到 scratchpad 并记入 manifest；同时记录
   窗口客户区左上角的屏幕坐标（原点）。12px 像素字在原图上难读，探针读图时应 zoom 放大细看；
   **编排者不代读、不摘要屏上文字**——摘要即泄题。
3. 探针 Read 图后返回一步 JSON：

```json
{
  "observation": "我在屏上看到了什么（一两句）",
  "current_goal_guess": "我以为目标是什么（对应说明卡「请边玩边说出你以为目标是什么」）",
  "action": { "type": "click|key|scroll|wait|stop", "target_desc": "点/按什么（按屏上原文描述）", "coordinate": [x, y] },
  "confusion": null
}
```

   `coordinate` 是 **PNG 像素系**；编排者执行时换算：屏幕坐标 = PNG 坐标 + 客户区原点偏移
   （截图若有缩放先除以缩放比）。`confusion` 为 `null` 或一句话原话——它就是 ⑤ 迷失点表的
   原始数据，逐字保留不转述。
4. 编排者用 computer-use 执行动作 → 新截图 → 回到第 3 步。回执只用 3.4 的固定模板。
5. **终止条件**：屏上明确完成态、探针自宣 `stop`、或达到动作上限（建议 60 步）。
   **15 分钟对探针不构成判据**（它不是人，契约 line 9–12 的时限只约束真人场）。

### 4.3 结束四问——只问问句，不发判据

结束后**只逐字问 KIT 表一「原文·念给玩家」列的四个粗体问句**（我现在要做什么？/ 至少两套 build
有何优势与代价？/ 我为什么输，下一次具体改什么？/ 为什么现在算完成，接下来能做什么？），
**逐字**记录探针原话，抬头标 `diagnostic`。**合格线不得发给探针**——契约 line 54–57 每问后面
紧跟合格判据（Q1 那行本身就含正确答案），逐字引整行 = 泄评分标准；KIT 表一「判据·仅评分者看，
勿念」一列对探针同样适用。无真实败局时第三问照契约 line 59 记 `unverified`，同样不许拿胜局编败因。

### 4.4 全程红线

- 不注入 state/seed、不预制存档、不挑 seed 重跑（契约 line 73–74）；探针撞上的随机性就是记录的一部分。
- 编排者对探针的全部输出不追问、不引导、不纠错；探针问问题时唯一合法回答是「只用你在截图里看到的信息」。

## ⑤ 判读与迷失点表式（沿用 KIT B/C 区，抬头标 diagnostic）

每场探针填一份表，**里程碑与表式与 KIT ② 观察表 B/C 区完全同构**（同一 0–8 号里程碑、同一栏位），
仅三处替换：时间戳列改为**步数**、抬头「玩家编号」改「探针编号 + diagnostic」、第 8 号里程碑的
终止条件由「完成态出现或计时到 15:00」改为「完成态或 stop/步数上限」。

**B 区（里程碑步数表）**：新游戏按下 = 第 0 步起算，逐里程碑（菜单目标读懂 / 进世界 / 世界定向 /
开始准备 / 抵强敌 / 按挑战 / 战斗结果 / 完成态或 stop）记「第几步」，未达成写「未达成」。

**C 区（迷失点记录）**：逐字抄探针每步 JSON 的 `confusion` 非空项与原地打转行为（连续 N 步
`current_goal_guess` 不变且无里程碑推进，建议 N=5，判读时写明取值）：

| 卡在哪（两个里程碑之间） | 步数 | 探针原话（逐字，抄 confusion / goal_guess） | 是否卡到无法推进 |
|---|---|---|---|

**产物**：逐步 JSON + 全部截图 + 各场 `saves.probe<n>_artifacts` 放 `reports/raw/` 下一个名字含
`diagnostic` 的子目录（忽略区）；判读汇总 md 拷 `reports/` 提交，文件名含 `diagnostic`
（如 `reports/agent_probe_diagnostic_<date>.md`），并附 ③3.4 的三条审计结论（每场：干净 / 作废 +
B 档时的污染记录）与 `git rev-parse HEAD`、`git status --short`。

## ⑥ 3 探针复现规则与局限

- 跑 **3 个独立探针**：同一 prompt、各自全新 context、互不知晓、互不共享任何一步（含存档，见 4.1）。
- 复现规则**镜像**真人门的「两人同一迷失点」（契约 line 83–84）：≥2 探针在同一里程碑间隔、
  同类 confusion 卡住 → 该迷失点列为**修复优先级最高项**，建议先修再招真人。
- **必须写明的局限（判读时逐条过）**：
  1. **先验相关**：三个探针是同型号模型，不独立——3/3 复现的证据力**弱于** 2 名独立真人复现。
     探针复现只回答「要不要先修」，**永不回答「能不能放行」**；放行判据只有一套，在契约
     line 82–84 与 KIT ③ 表二，本协议一个字不碰它。
  2. **感知假迷失点**：12px 像素字误读、以及**未发现滚动**（世界屏内容实测 488px > 可视区 352px，
     折叠线以下的内容对没滚动的探针等于不存在）都会产生假迷失点。判读每条 C 区记录前，先回看
     该步截图核对：信息确实不在可视区内 → 真迷失点候选；信息在屏上而探针没读出来 → 标注
     「感知局限」，单独归类，不与真迷失点混计。

## ⑦ 明确不做（每条给依据）

- **不写任何 repo 代码/harness**：判据④ `tools/**` 零新增；契约 line 88 不授权新通用 gate/harness。
  截图循环、备份命令、探针 prompt 全部活在 session scratchpad，跑完即弃。
- **不注入 state/seed、不预制存档、不挑 seed 重跑**（契约 line 73–74）。
- **不把探针成功当作跳过/替代真人的理由**（契约 line 82）。
- **不改游戏内容/数值来迎合探针**：真人门前不 scale 未验证内容；探针发现的迷失点，修复也只准做
  三屏信息层级（契约 line 88–90），所有状态仍经 reducer，所有展示仍是既有 state/report 的 projection。
- **不用 `shot_runner.gd` 合成图代替真窗口截图**：那是另一类诊断素材（契约 line 73–74），且探针必须
  看到与真人同一块 framebuffer。

## ⑧ 与真人门的关系

一句话：**它使真人更省，不使真人更少。** 探针把「屏上信息不足」这类最贵的翻车提前暴露并修掉，
让三名真人（契约 line 82–84，唯一的放行判据）到场时不再撞已知的坑；无论探针跑出什么结果，
真人门仍需 3 名独立真人完整跑完，KIT 的跑单、观察表与判决表一字不变。

## ⑨ 实战修订记录（v1.1 · 2026-08-06 pilot 后）

首轮 pilot（3 场，判读见 `reports/agent_probe_diagnostic_2026-08-06.md`）暴露的协议改进项，v2 生效：

1. **污染申报提前到第 0 步**：B 档探针须在第一步 JSON 前先输出一次注入物清单（P3 自我批评：A/B 类
   开局即在上下文，它到步 26 才开始申报）。跑后 M1 审讯保留（两道都做）。
2. **驱动员滚动幅度入模板**：探针只说方向时，驱动员用**恒定幅度 x3**；探针可显式给 `scroll_amount`。
   首轮 P3 步33/37 驱动员自选 x7/x5，已记账为偏差。
3. **方向键焦点顺序警示**：焦点走控件序而非地图空间（P3 步19 实测）——探针说明里不提示
   （那是屏的问题不是探针的），但驱动员判读时把「焦点跳去按钮列」与「迷失」区分开。
4. **首条消息的环境说明句**（硬件监控横幅一类）自 v1.1 起为固定模板的一部分，不再算偏差。
5. **胜场也要留观察位**：终局问答与判读表补「胜利的代价你能解释吗」维度（S3 发现：败局观察面板
   只管败局，胜利掉 108 血无归因）。
