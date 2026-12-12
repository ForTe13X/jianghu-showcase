# 《行者江湖》可行性分析报告

> 2026-07-02 · 基于 messages.md（与 GPT-5.5 Pro 的 6 轮对话，7301 行）、Phase 0 合订文档（4169 行）、godot-game-pipeline.skill（SKILL.md + 5 份 references + scripts）的全量深读。
> 分析方式：6 个维度并行深读 → 每个维度的结论由独立怀疑者逐条核实（holds/weakened/refuted）→ 完整性批评家补漏。以下只保留经核实成立或明确标注被削弱的结论。
>
> **历史分析边界（2026-08-05）**：本文保留当时论证，不再作为当前 local-map 范围权威。ADR-0005 已否定“16×16 grid 成为 LocalMapSpec 子集”，ADR-0007 又退役首版三张手工图、`EntryContext`/`LocalMapSpec` 与 seed+delta 承诺；当前权威见 `PROJECT_CHARTER.md` 与 ADR-0007。

---

## 一、总评

**方向可行，路线正确，规模是唯一的大敌。**

1. **divide & conquer 计划本身是同类个人项目方案里的上乘之作**：基于数据流契约（而非功能直觉）的模块拆分、每模块的输入/输出/"不负责"三段式 contract、prototype/package 双层沉淀、LLM 只提案不改状态、任务粒度定义（1-3 文件/50-300 行/1 测试组）——这些判断全部正确，且与你已亲手验证过的 godot-game-pipeline skill 哲学（决策确定性、LLM 只叙事、headless 验证）高度同构。**没有方向性错误，问题都是可修的执行细节。**
2. **但全量 10-lab 走到清河县 vertical slice 的诚实工期是 660–1250 有效小时**，按每周 10–15 小时业余时间折算 14–27 个月（中位约 20 个月）。外部参照系更严酷：Stoneshard（局部地图/出行撤离循环的直接模板）约十人团队做了 5 年多还没到 1.0；RimWorld 全职 5 年；Kenshi 一个人 12 年。江湖的纸面范围（三层地图+群殴+犯罪追捕+关系婚姻+经济模拟+LLM 层）是这些参照对象的**超集**。AI 辅助的效率倍增是真的，但只作用于写代码的部分——参照系显示这类项目的时间大头在内容生产和调优，恰是 AI 增益最低的区域。
3. **正确的心态设定**：要么按"3–5 年爱好项目"心态走全量版（Kenshi 证明这条路存在），要么先走 8–12 个月的砍价版（3 支柱，见第五节）证明核心循环好玩，原 10-lab 计划降级为第二年路线图。**两者都可行，骑墙（按一年项目心态做全量范围）不可行。**

---

## 二、divide & conquer 计划：Pro / Con

### 做得对的（经核实）

| # | 优点 | 说明 |
|---|------|------|
| 1 | 契约驱动拆分 | 跨模块影响一律经 Report/Event 中介（Combat 输出 RelationshipRelevantEvents 而非直接改关系），边界成熟 |
| 2 | prototype/package 分离 | 直击 vibe coding 最大死因（hack 上叠 hack），"原型不进主线、重写干净版"是全计划对 AI 代码质量最有效的单条纪律 |
| 3 | LLM 权限设计 | "提案→validator→reducer" 三层与 skill 的 pluggable-ai 哲学逐字同构，且 Relationship lab 明确可先不接 LLM |
| 4 | session protocol 思想 | repo 文件是长期记忆、一 session 一任务、HANDOFF 交接——与 Claude Code 的文件驱动工作方式天然契合 |
| 5 | 测试选型 | 必测项（战斗公式/RNG/掉落/热度/关系事件/世界 tick/地图可复现/存档迁移）几乎全是纯函数 state-in/state-out，GUT + golden replay 技术上成立 |
| 6 | 螺旋顺序大方向 | Core 最先、Combat 第二（最大乐趣假设尽早证伪）、LLM 倒数第二，都对 |

### 结构性问题（按严重度排序，均有缓解手段）

**1. Combat 与 Local Map 的地形耦合被低估（高）**
Combat lab 的验收全依赖地形（卡位、逃跑点、弩手占高点、窄巷），但 Combat contract 输入（EncounterSetup/CharacterState/BattleConfig/RngSeed）没有任何地形表示，EncounterSetup 全文档无字段定义。
→ **缓解**：把最小 TacticalMapSpec（墙/出口/窄口/高地的 16x16 手工 grid）写进 EncounterSetup contract 第一版；Combat lab 内置 3 个手工 arena 拓扑，1v6 验收必须在多个拓扑上通过；该 grid 后续成为 LocalMapSpec 的子集，避免两套地形表示。
（对抗验证注：原始"伪验证"担忧被削弱——lab 范围本就含地形；真实风险是**地形表示分叉**，不是漏做。）

**2. Walking skeleton 无排期（高）**
计划说 skeleton"必须一直活着"，但阶段 0–8 路线图没给它任何时间点，默认会滑到阶段 8——重演它自己警告的"每个模块都很酷但拼不起来"。
→ **缓解**：skeleton 定为**阶段 2 的硬性出口条件**（菜单→stub 地图→一次遭遇→掉落→存档→退出，headless 可跑），此后每阶段至少一次骨架接入 commit。更激进（也更适合动机维持）：第 1–2 周就先搭 skeleton v0，Core 的 CharacterState/RNG 作为 skeleton 的第一批器官长进去。

**3. 文档官僚制风险（高）**
6 份文档 × 10 lab = 60 份活文档 + 手工 ids_and_tags 登记。过期的 HANDOFF/SPEC 被 session protocol 强制喂给每个新 AI session，**比没有文档毒性更大**。（对抗验证注：计划原文是"lab 开始前才建目录"、维护者主要是 agent，风险被部分削弱——但腐烂风险仍真实。）
→ **缓解**：每 lab 精简到 3 份（SPEC+CONTRACT 合并；覆盖式 STATUS.md 替代追加式 HANDOFF，只留 git 拿不到的三项：已知问题/下次建议/不要做；TODO 进 backlog）；ids_and_tags 不手工登记，由 content linter 从 data 文件自动提取校验。

**4. golden replay 会退化成橡皮图章（高）**
活跃调平衡期，全量精确 golden 天天红，几周后必然无脑 `--update-goldens`，防护归零。
→ **缓解，分三层**：
- **结构不变量**（不崩溃/无负 HP/事件序列合法/逃跑后无伤害记录）：永远精确断言；
- **统计属性**（1v6 胜率区间、掉率置信区间，数百 seed 聚合）：容忍调参；
- **精确 golden**：只留给已冻结层（RNG 流、save migration、地图生成、reducer）。

**5. "待决定"项无决策机制（高）**
Phase 0 列了 7 项待决定（战斗制式三选一、local map 尺寸、横竖屏、美术分辨率 16/24/32、agent server 技术栈…），但没给任何一项设定决策时点或 ADR 承接流程。其中**战斗形态直接阻塞排第二的 Combat lab**，且整套 golden replay/批量模拟只在离散确定性模拟下成立；**美术分辨率悬而未决时先产资产会全部返工**。
→ **缓解**：开工前用两个短 session 出 ADR：(a) 引擎 = Godot 4.x + GDScript + 钉死精确版本号（本机与容器同版）；(b) 战斗 = 固定 tick / 回合制确定性模拟，不用引擎物理做判定，渲染只做插值。

**6. 三份 lab 清单互不一致 + Economy 失踪（中）**
messages.md 的 10 课题清单、messages.md 的 repo 结构（9 个 lab，含 pursuit_lab/ui_lab、无 economy）、Phase 0 的 Godot 目录（6 个 lab，含 economy_lab）互相不同。Economy 在 Phase 0 里是一等公民（独立 contract、tick 顺序第二、Lab 5 候选），在最终 10 课题清单里却消失，而 Law 的验收（商店拒售/黑市压价）依赖它。
→ **缓解**：做一次显式的"以哪份为宪法"的裁决——**以 Phase 0 文档为准，冲突处回写修订**（Phase 0 晚于计划产出，且吸收了你第 6 轮关于经济系统的补充）。

**7. Godot 单工程内 lab 隔离不成立（中）**
class_name 是全局命名空间且需 --import 注册：任何一个 lab 的脚本解析错误会破坏全工程 headless import，阻塞其他 lab 的测试。"每个子项目能单独跑/可以失败"在单 Godot 工程内并不天然成立。
→ **缓解**：废弃/prototype 目录放 `.gdignore`；prototype 类名加 lab 前缀；CI/hook 的 import 检查报告到具体文件。

**8. 验收依赖其他 lab 是系统性模式（中）**
Loot 验收依赖 Boss 和追捕存在、Law 验收依赖 Combat 和 Economy、Relationship 验收（"NPC 不是工具人"）本质需要 Story 域内容。
→ **缓解**：给每个 lab 区分**机制验收**（本 lab 内可判定：数值/API/测试）与**体验验收**（挂到 skeleton 集成节点后才判定），写进各 ACCEPTANCE_TESTS.md。

**9. CI 与备份完全缺失（中，但便宜）**
全计划无 CI/CD 讨论，"每次改完跑测试"全靠 session 内自觉；且 E:\Documents\Dev\Jianghu 目前不是 git repo，无远程备份——20 个月的项目跑在单块硬盘上。
→ **缓解**：day 1 `git init` + GitHub 私有 remote + session 结束 push（可用 hook 自动化）；GitHub Actions 第一个月不配（本机 hooks 够用），等 golden replay 稳定后再上。

**10. 移动端 LLM 部署形态空白（中）**
agent server 是独立 Python 进程（HTTP/WebSocket），而最终平台是 Android APK——手机上这个 server 跑在哪（云端谁付钱/局域网限家用/砍掉=永远 MockLLM）零讨论。Android 9+ 默认禁 cleartext HTTP，连局域网 server 还需要 Gradle build 开 usesCleartextTraffic。
→ **缓解**：第一版进程内 MockBackend（见第六节），把"移动端联网形态"作为显式待决 ADR，与"自用还是分发"的决策绑定。

### session protocol 的 Claude Code 化（从"约定"升级为"强制"）

计划的 protocol 是按"每次手工粘贴 15 行开场 prompt"的 ChatGPT 范式写的。在 Claude Code 里应改为：
- **CLAUDE.md**（每 session 自动注入）：项目一句话、5 条铁律（LLM 只提案/随机必走 RngService/状态只由 reducer 改/新 ID 必登记/改 public contract 必同步 CONTRACT.md）、常用命令块（import/test/sim/lint 的完整命令行）、目录地图；
- **hooks 硬化纪律**：PostToolUse（Edit/Write *.gd 后跑 `python tools/check_gd.py <文件>`——GDScript 无编译期，这是防 AI 带着语法错误叠代码的最大安全网。2026-07-03 S0a 实测修订：原设想的 `--import` + grep **对坏脚本沉默通过，不能当门**，真门是每文件 `--check-only`，见 ADR-0001）；Stop hook 跑快速单测；
- **权限约束**实现"不要修改无关目录"；
- **session 必读集硬上限约 500 行**（CHARTER≤100 行 + 当前 lab 的 SPEC/CONTRACT/STATUS）——4169 行合订文档若整包投喂，会复刻它自己要解决的 context rot。合订文档 README 自带的"拆分使用方式"与此一致，直接照做。

---

## 三、与 godot-game-pipeline skill 的结合

**定位一句话：哲学高度契合、工具链部分可直接复用、但规模假设完全不同（skill 源自单场景棋盘游戏）。**

### 直接可复用（经核实）

| 资产 | 用法 |
|------|------|
| headless 验证闭环 | --shot 单帧 + --demo 多帧 auto-play + **grep `signal 11\|FATAL\|out of bounds`**（不是只 grep SCRIPT ERROR——use-after-free 是原生信号）。多帧冒烟应制度化为 skeleton 的 CI 冒烟测试 |
| pluggable AI 哲学 | 与江湖 LLM 权限设计同构；HelperBrain 的 fail-emit（失败路径也必须发信号，否则 UI 卡死等待）、key 校验丢弃陈旧回复、debounce——直接服务"断网时游戏不卡死"的验收 |
| 录 demo 管线 | 每完成一个里程碑（群殴成立/出行循环成立/围捕成立）自动产出带解说字幕的演示视频——对动机维持价值极大。注意：video 合成部分改造成本低，但它依赖游戏暴露 auto-play hook，"自动出行 bot"本身是不小的工程（与 golden replay 是同一笔投资） |
| art sampler hook | 一屏铺开全部装备图标/tile/状态图标截图验证，比逐个游玩到达高效得多；对稀有掉落这类"随机抽不到"的边缘 case 必须强制实例化 |
| CJK 基础设施 | 容器内置 NotoSansSC、emoji-tofu 警告、字幕 fontsdir 规则——对中文武侠项目即插即用 |
| gl_compatibility 渲染器 | skill 的默认恰好是 Godot 官方对 Android 低端机的推荐后端，从 day 1 沿用可避免后期迁移 |
| export exclude_filter | 直接回答"10 个 lab + DevHooks 怎么不进最终包" |
| GFW 环境构建 gotcha | Aliyun apt + Tsinghua pip + gh-proxy，重建管线时直接继承 |

### 完全没覆盖、需从零建（grep 验证零命中）

TileMap/TileSet、Android 导出链（SDK/keystore/Gradle/export templates）、存档系统与版本迁移、GUT 测试框架、数据驱动内容管线 + content linter、多场景大型 repo 组织。**AgentLab 的 server 侧（prompt 管理、结构化输出解析容错、IntentValidator、MockLLM 测试桩）也是被"哲学同构"叙事掩盖的缺口**——skill 的 narrator 是进程内纯装饰文本，江湖要的是 proposal+validator 管线。

### 三个必须做的工作流修正

1. **混合验证策略，Docker 降级**：Windows 11 上主开发循环用**本机 Godot 控制台版**（`Godot_v4.x_win64_console.exe`）——--import、GUT、--sim 原生可跑，无容器启动开销、无路径转换坑、无 NTFS bind-mount I/O 损耗。Docker 容器只留三个场景：录 narrated demo（需要 Xvfb+x11grab+ffmpeg）、正式导出、（将来的）CI。
2. **不要教条 headless——人可以开编辑器**。skill 的 no-editor 约束来自容器的物理限制，不是工程优越性。你坐在 Windows 桌面前：TileSet terrain 配置、场景视觉检查、远程调试器、Theme 调整，在 GUI 里是分钟级、纯代码里是天级。正确分工：**Claude 写代码/跑测试/headless 验证；人用编辑器做编辑器擅长的事**（.tscn/.tres 是文本格式，Claude 可读写编辑器产出）。唯一要防的：编辑器保存会重排 .tscn 造成 diff 噪音——约定"编辑器产出的资产文件由人提交"。这一条把"程序化 TileSet builder 前置投入"从必需降为可选。
3. **hook 体系升级 + 沉淀为 shared 组件**：skill 的 --screen 跳转对棋盘游戏够用，但江湖的深层状态（通缉热度 3 级、婚姻线中期、boss 二阶段）到达不了——需要 `--scenario <json>` / `--load-save <file>` / `--seed <n>` 级别的状态注入，否则截图和 auto-play 覆盖不到 crime/pursuit/relationship 这些最核心的系统。且 day 1 最重要的 hook 不是 --shot 而是 **`--sim <scenario> --seed <n> --runs <k> --out <json>`**（批量模拟，Lab 1/2 的主验证通道）。所有 hook 做成 shared core 的 DevHooks autoload，不要 10 个 lab 各复制 30 行。
4. **另一个高价值发现**：Phase 0 合订文档 4169 行里**完全没有出现 headless/--shot/docker 任何字样**——你已亲手验证过的工作流还没写进项目宪法。repo 化时补一份 ADR/在 SESSION_PROTOCOL 规定每个 lab 标配 --sim/--shot/auto-play hook 和验证命令，是最高性价比的补全。
5. **反模式警告**：skill 的"单 Main.tscn + 全量重绘 UI"模式在 lab 小 demo 里可以用（正是其适用规模），但不可带入正式 game_shell——写一条 ADR 显式声明。

---

## 四、Godot 技术判断（关键结论）

1. **坚持纯 GDScript，不上 Rust/GDExtension/C#**。标称规模（400 tile daily tick、回合制战斗、离线 1000 场模拟）在 GDScript 性能量级之内；GDExtension 意味着 Windows+Android 双目标交叉编译和 AI 单语言可编辑性的丧失。保留"core 不依赖场景树"作为未来移植逃生门。**但要给这个前提做一次 benchmark**（Core lab 里花一个 session 跑一场典型群殴 resolve 的耗时），别让最承重的性能假设裸奔。
2. **战斗形态 ADR 必须前置**（见上文问题 5）——golden replay、1000 场批量模拟、BattleSim.resolve(setup, seed)→BattleReport 全部只在离散确定性模拟下成立。
3. **跨平台 float 确定性**：GDScript 整数运算与 RandomNumberGenerator（PCG32）跨平台确定，但 float 超越函数（pow/sin/exp）在 x86-64 与 ARM 上不保证位级一致。**sim 核心全整数/定点化**（伤害、heat、价格、概率用整数万分比）。实际利害中等（golden replay 主要在开发机跑），但预防成本低、事后改造成本高，值得 day 1 立规。
4. **存档用 JSON，绝不用 .tres+load()**（Resource 反序列化会实例化内嵌脚本 = 存档可执行任意代码；跨版本也脆弱）。注意 `JSON.parse_string` 把所有数字变 float64——load 后做 schema-driven 的 int() 归一化。**原子写盘必须手写**：temp 文件 + rename + N 份轮转备份（Android 随时杀进程，进程死在写盘中途 = 坏档），写进 SaveManager 的 CONTRACT。
5. **RNG 纪律三条**（content linter 静态扫描强制）：禁用全局 randi()/randf()/shuffle()；sim 单线程；遍历 Dictionary 消耗随机时按排序后 key 遍历。另加 **per-system RNG stream 隔离**——否则每接入一个新系统都会改变 RNG 消耗顺序、击穿全部既有 golden replay。这是计划没提的"每阶段都要付的隐性税"。
6. **golden replay 实现**：fixture = {seed, setup, command sequence}（JSON 入库）→ headless 跑 → canonical 化 event log（key 排序、数值定点字符串）+ 终态 hash 全文比对；state_hash()/to_dict 必须做 canonical key 排序，否则等价 state 得到不同 hash，产生大量假阳性。
7. **Android**：hello-world APK 导出 + 触控冒烟应前移到阶段 1–2（不做任何移动功能，只验证链路）；S1 写 project.godot 时就定 stretch=canvas_items + 移动可用的基准分辨率（零成本决策点，别无脑继承 skill 的 1280×720 桌面习惯）；监听 NOTIFICATION_APPLICATION_PAUSED 立即落盘；卸载即清空 user://，长期玩的游戏要有存档导出口。
8. **vibe coding 特有风险**：LLM 训练语料混杂 Godot 3.x/4.x API——大多数旧 API 误用是编译期错误，会被编译门拦截（代价是重试而非缺陷入库。2026-07-03 S0a 实测修订：拦截靠的是 `tools/check_gd.py` 的每文件 `--check-only`，`--import` 本身对坏脚本沉默通过）；真正危险的是 deprecated-but-working 的用法，靠 linter 规则逐步积累。

---

## 五、单人规模与内容的诚实账

### 被低估的复杂度（经对抗验证校准后）

- **Combat lab 实际是"带地图格的小型战棋内核"**，不是纯数值模拟：包围/夹击要邻接判定、窄巷要通行阻挡、弩阵要开阔地判定、"先杀捕网手"要目标选择 AI。合理预期是 **20–30 个 session**，不是 8–10 个。好消息（对抗验证的重要校准）："压迫感"的主要来源是 11 种**确定性规则修正**（行动经济/包围惩罚/夹击加成/压制值/捕网克轻功），是数值系统不是小队规划 AI，7 种角色分工可以用简单 utility 规则起步。
- **局部地图程序生成是"生成器代码 20%，修退化输出 80%"** 的领域：连通性、撤离点可达性、隐藏入口不被堵死，每条都要人工看大量 seed 输出。缓解：--shot 让 Claude 自查 + 手工锚点占比调高；砍价版直接用 3 张手工地图。
- **关系系统的难点不在 10 维向量（那只是数据结构）**，而在每一维都需要专门的表现层内容支撑，否则玩家感知不到"敬重高亲近低"与"亏欠高亲近低"的区别。内容极重、AI 辅助效率最低（情感节奏文本）。
- **体验验收的人工时间没入账**："群殴压迫感成立""NPC 不是工具人"需要数十轮人工试玩调参，每轮 1–2 小时。计划周节奏里只有周五半天试玩。

### 三个真正的资源缺口

1. **像素美术无来源方案**（最大无解区）：仅锦衣卫围捕就要刀手/盾手/弩手/捕快/锁链手/高手/头目 7 种单位动画。skill 的程序化美术是棋盘卡牌图标级别，救不了。现实选项：极简色块/字符风格顶住第一年 → 买 itch.io 资产包（武侠题材稀缺）→ AI 生成+人修。**必须在 Asset Kitchen SPEC 里显式选一条**。CJK 像素字体（Fusion Pixel/Zpix，查 OFL 授权）要早锁定——中文武侠 + LLM 生成文本 = 手绘 bitmap 字体必然缺字。
2. **音频规划完整度是 0%**：4169 行文档 grep "音乐/音效/BGM/audio" 零命中。skill 的 math-synth 是电子音，对武侠氛围（古琴/箫）基本不可用。UI/打击音效可以 math-synth 顶住；BGM 用 CC 授权中国传统器乐或前 12 个月静音——但要写进 SPEC，别让这个维度在项目意识中不存在。音频对"压迫感"（增援脚步声、包围时音乐变化）其实是低成本高回报区。
3. **内容填充量**：清河切片 = 26 个带分支的关系事件 + 5 个 NPC 档案 + 12–14 地点 + 5 farm 点 + 3 Boss（各含多种打法+逃课+后果）+ 30 装备 + 20 功法 + 词条掉落表 + 主线 7 条进入路径。好消息：在 Claude Code 工作流里"按 schema 批量生成 data 文件 + linter 校验 + 人工审"天然就是 LLM 离线内容工厂——但应把它显式写成管线（生成 prompt 模板 + 审核 checklist），而不是散落在各 session 里。

### 动机维持（自嗨型项目的头号死因）

按计划顺序，前几个月主要是纯文本系统（周五试玩缓解了"完全看不到东西"，但看到的不"像游戏"）。解药三件套，全部利用你已有的管线：
1. 第 1–2 周先建 walking skeleton v0（色块小人 + 网格 + 一次可点击的遭遇战），Core 作为它的器官长进去；
2. 规定"每个 lab 必须有 Godot 可视化 debug 场景"（战斗回放渲染、地图 seed 浏览器、关系向量面板）——计划已有部分条款（MapDebugOverlay、"有固定 demo"），只差升格为"可 --shot 截图的场景"这一行纪律；
3. 每完成一个里程碑用录像管线产出一段带解说的 demo 视频。

### 砍价版（8–12 个月，350–500 小时）

保留 3 支柱：
1. **出行-搜刮-撤离循环**，但砍程序化地图生成——手工 3 张固定 local map（竹林道/废镖局/黑风寨），保留 LocalMapSpec 接口以便日后换生成器；
2. **群殴战斗 + 简化犯罪追捕**——热度从四维砍到两维（罪行+热度），只留六扇门砍锦衣卫；犯罪是群殴最好的"为什么打"语境，二者互相成就；
3. **Loot/Buildcraft 按原规模**（30 装备/20 功法/5 build）。

砍掉/冻结：婚姻整体冻结、关系降为单 NPC 友情线（注意：这与 Phase 0 已决定清单"关系婚姻是核心系统"冲突，**是一次显式的宪法修正，要写 design change ADR，不是静默降级**）；LLM agent server 整条砍掉用 mock 模板（它本来就排阶段 7，断网可玩是既定原则，砍它零风险）；非线性任务图降为 1 个硬编码主线案件 + 3 种解法；Mobile Shell 推迟（但 hello-world APK 链路验证保留）。

**砍价的更硬依据（漂移鲁棒性）**：核心定位在一场对话里翻转了三次（门派经营→刷子沙盒→个人行者），零可玩验证。Core/RNG/存档/战斗内核/地图生成在三次翻转中全部存活（漂移鲁棒资产）；Relationship 10 维/婚姻线/清河 5 NPC 档案是漂移最脆弱的内容层。**先做无论愿景怎么漂都不会白做的层。**

---

## 六、第一个月实施方案（下周可动手）

### Week 0：repo 化（2–3 个 session）

1. `git init` + GitHub 私有 remote + `.gitignore`（首行 `.godot/`，加 `reports/raw/`）；
2. 最小目录集（**不要一次建满 10 个 lab**）：根目录 README/PROJECT_CHARTER/SESSION_PROTOCOL/CLAUDE.md；`godot/`（project.godot + core/ + labs/_TEMPLATE + labs/combat_lab + **tests/{unit,sim}**——注意 GUT 是 Godot addon，测试必须在 res:// 内，计划原文把 tests 放 repo 根是硬伤）；`godot/data/schemas/`（同理，schema 单一来源要在 res:// 可达处）；`docs/adr/`；`tools/`（Python：linter/golden diff，不用 GDScript 写工具）；
3. 文档从 Phase 0 合订文档**裁剪**（几乎零新写作量）：CHARTER ← 铁律+支柱+非目标压缩到 100 行内；SESSION_PROTOCOL ← 09 近乎原样；ids_and_tags ← 11 §1-2；4 份 ADR 正文（引擎+版本 pin / 战斗形态 / state-first / LLM 提案制）；
4. 顺手修 Phase 0 文档的已知问题：ADR 编号三套互斥（统一一套）；ROADMAP.md 死引用（创建或删引用）；glossary 补上（这个项目自造术语密度极高，是防 session 术语漂移的最低成本护栏）；ID 格式统一（npc.qinghe.lin_wan 带 namespace 为准）；RelationshipState schema 补 commitment 维度或从玩法文档删掉；WorldDelta.target_path 的点号歧义定分隔符规范（ID 含点号时路径无法无歧义解析——这是 8 个 sim module 写状态的唯一通道，比缺 schema 更底层）；
5. `assets/LICENSES.md` 建空文件养习惯；CHARTER 里写一行"本项目当前立场：自用（三选一：自用/免费分发/商业化）"和月度预算上限。

### Week 1–2：Lab 1（Core State & RNG，约 8 session）

S1 脚手架（project.godot：gl_compatibility + stretch=canvas_items + 移动可用基准分辨率；GUT addon + 1 个 sanity 测试 + RUN_TESTS.md 固化命令，注意 `-gexit` 不加进程不退出、部分版本退出码不可靠）→ S2 RngService（命名流：world/tile/encounter/battle/loot/agent_variation）→ S3 CharacterState + Stats → S4 Tags + StatusEffect → S5 GameEvent + WorldDelta → S6 Reducer skeleton + state_hash（**canonical key 排序 + 定点浮点**，否则 golden 全是假阳性）→ S7 SaveVersion + 原子写盘 + migration 链骨架 → S8 golden replay harness v0 + 一次 benchmark（典型战斗 resolve 耗时，验证 GDScript 性能前提）。

### Week 3–4+：Lab 2（Combat & Group Fight）+ skeleton v0

- **诚实预期 20–30 session**（它是小型战棋内核，不是数值表）；
- day 1 建 `--sim` hook；"群殴压迫感"翻译成六条可判定断言，参数扫描验证：矩阵 {1v1,1v3,1v6} × {normal, master(轻功+烟雾+控制)} × {开阔地, 窄巷, 有逃跑点} × {带/不带捕网手+弩手}，每格 300–500 场：
  1. normal 1v6 硬刚胜率 < 10%；
  2. 有逃跑点时 escape 率 30–60%；
  3. master 备战后 win+escape ≥ 70%；
  4. 1v3 对 1v1 的受击比 > 3；
  5. 先杀捕网手使 escape 率提升 ≥ 20pp；
  6. surrounded 状态回合受击显著更高。
- 产物两层：每场 BattleReport JSON（原始文件 gitignore，只提交被 bless 的少量样本）+ 聚合 report.md（自动标注未通过断言）——调参 session 的任务从此固定为"读 report，只调 X，重跑扫描，贴对比表"；
- **战斗层不用精确 golden**（调参期必炸），用结构不变量 + 统计断言；精确 golden 只保护 Lab 1 的 reducer/RNG/存档；
- skeleton v0（2–3 session）：菜单 → 固定 EncounterSetup 跑一场战斗 → 文本显示 BattleReport → 存档退出。

### 同期配套

- hooks 两个：PostToolUse 编译门（`tools/check_gd.py`；S0a 实测 `--import` 非门，见 ADR-0001）、Stop 跑快速单测；
- content linter 先做 4 条规则（ID 重复/引用存在/tag 注册/loot 权重>0）；
- Agent 层第一版**进程内** IAgentBackend + MockBackend（模板池 + agent_variation_seed，约 200 行 GDScript）+ IntentValidator；intent schema day 1 版本化（AgentProposal 加 schema_version 字段——现有草案缺这个）；Python server 推迟到阶段 7；
- **明确推迟**：Asset Kitchen、Android 功能（只保留一次 hello-world APK 链路验证）、真 LLM、录像管线（等第一个值得录的里程碑）、其余 8 个 lab。

---

## 七、没人替你做的元决策（按重要性）

1. **"自用还是分发"三选一写进 CHARTER**。它上游决定：LLM 架构（联网 API/本地 SLM/mock——把自己的 API key 打进 APK = 公开送钱+违反服务条款）、资产授权级别、以及是否在乎版号（个人开发者国内商业发行基本不可行，含运行时生成内容还涉及生成式 AI 备案）。当前所有分析默认自用，但这个默认本身是个未做的决策。
2. **"作者是唯一玩家"要显式选择**。"群殴压迫感"由知道所有机制的设计者本人判定，存在系统性偏差（压迫感依赖信息不对称）。便宜的补法：每个里程碑找 1–3 个朋友试玩，只观察不解说——他们第一次遭遇 1v6 时本能硬刚还是找逃跑点，这个信号你自测永远拿不到；录像管线可以录他们的完整局（单人开发者最接近用户研究的工具）。如果决定"唯一玩家就是我"，那就写进 CHARTER——它会反过来松绑大量验收标准和 UI 打磨投入。
3. **设计变更协议**。愿景在纯讨论中翻转了三次，第一次玩到 Combat demo 后再翻一次的概率不低（"个人行者改回带 1–2 同伴的小队"是群殴设计天然诱导的方向）。在 SESSION_PROTOCOL 加一类 design change ADR：愿景级变更必须列出受影响的 contract/schema/文档清单。
4. **钱账**：开发期 Claude Code 订阅是最大单项（Max 级 × 20 个月 ≈ $2000–4000，可能超过其他所有成本之和）——砍价版同时是省一半订阅费的方案。运行时 LLM 自用场景每月几美元量级，不构成风险。Google Play $25 一次性。

---

## 附：对抗验证纠正的典型误判（避免你被常见说法误导）

- ~~"战斗形态从未声明"~~ → Phase 0 明确列为待决定项；真问题是**无决策时点**。
- ~~"前 4–7 个月纯文本看不到画面"~~ → 计划有每周四接骨架/周五试玩；真问题是看到的不"像游戏"，动机风险仍在但被夸大。
- ~~"HelperBrain 可直接照搬进 AgentLab"~~ → 哲学同构 + 客户端细节有用，但 server 侧（validator/MockLLM/prompt 管理）是全新工作。
- ~~"60 份空文档 day 1 制造假进度"~~ → 计划原文是 lab 启动才建目录；真问题是**过期文档毒化 session**，解法是精简+覆盖式 STATUS。
- ~~"JSON 数字 float64 会破坏 seed 复现"~~ → <2^53 的整数在 float64 中位级精确；真问题只是类型归一化卫生。
- ~~"内容数据也不能用 .tres"~~ → 自产内容不存在不可信来源问题；存档用 JSON 的论据不迁移到内容数据（内容 JSON 仍推荐，但理由是 diff/linter 友好，不是安全）。
