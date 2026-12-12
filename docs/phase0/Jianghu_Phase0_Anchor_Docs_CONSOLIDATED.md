# 《行者江湖》Phase 0 Anchor Docs 合订版

版本：v0.1  
日期：2026-06-29

> **历史 anchor，不是当前执行契约。** local cell / 三张手工图 / `EntryContext` / `LocalMapSpec` / seed+delta 的首版承诺已由 ADR-0007（2026-08-05）取代；当前范围以 `PROJECT_CHARTER.md`、现行 lab CONTRACT 与 ADR-0007 为准。原文保留用于追溯。


---

<!-- Source: 00_README.md -->

# 《行者江湖》Phase 0 Vision Anchor 文档包

版本：v0.1  
日期：2026-06-29  
状态：用于 anchor vision、启动 repo、约束 vibe coding session 的初始文档。不是最终设计，不是承诺清单。

## 项目一句话

**一个以个体“行者”人生为核心的像素武侠开放世界 RPG：玩家在 world tile + local cell map 的江湖中出行、farm、刷装备武学、研究 build、结交朋友、恋爱成婚、行侠或旁观、偷学或作恶，并承受关系、经济、官府、群殴追捕和世界演化带来的后果。**

## 文档索引

| 文档 | 用途 |
|---|---|
| `01_PRD.md` | 产品需求文档：目标、范围、用户、核心支柱、MVP/非目标、验收指标。 |
| `02_CONCEPT_AND_VISION.md` | 概念与世界观 anchor：行者、江湖人生、入世/出世、关系、邪道代价、群殴美学。 |
| `03_GAMEPLAY_DESIGN.md` | 玩法文档：核心循环、farm/build、战斗、boss、关系、婚姻、犯罪、开放世界。 |
| `04_WORLD_TILE_LOCAL_CELL.md` | 开放世界地图范式：world tile + local cell + micro scene。 |
| `05_ECONOMY_AND_WORLD_SIM.md` | 经济系统与世界模拟：抽象、模块、资源流、价格、民生、势力、tick。 |
| `06_CONTROLS_AND_UX.md` | 操作与 UX：PC/mobile 操作、通勤 farm、信息呈现、日志、存档。 |
| `07_ENGINEERING_PRINCIPLES.md` | 工程原则：modular、plug-and-play、loose-coupled、configurable、deterministic。 |
| `08_PHASE0_PLAN.md` | Phase 0 计划：目标、产物、验收、目录、风险、DoD。 |
| `09_SESSION_PROTOCOL.md` | vibe coding 防 session rot 工作协议：prompt 模板、handoff、commit、测试。 |
| `10_MODULE_CONTRACTS.md` | 初始模块边界与 contracts：core/world/local/combat/loot/law/relation/economy/agent。 |
| `11_DATA_AND_SCHEMA_GUIDE.md` | 数据、ID、tag、save、content linter、schema 规范。 |
| `12_VERTICAL_SLICE_QINGHE.md` | 第一块可玩切片“清河县行者篇”：地点、NPC、线索、boss、逃课、执法。 |

## 使用方式

建议将本文件夹直接放入 repo 的 `docs/phase0/`，并将其中关键文档复制/拆分到：

```text
PROJECT_CHARTER.md
SESSION_PROTOCOL.md
docs/design/
docs/adr/
labs/<module>/SPEC.md
labs/<module>/CONTRACT.md
```

Phase 0 的核心任务不是“开始做游戏”，而是建立：

```text
1. vision 不漂移
2. 模块边界清楚
3. 数据协议统一
4. vibe coding 每次 session 有上下文入口和出口
5. 以后所有 prototype 都能沉淀成 reusable assets/components
```

## 最重要的设计铁律

```text
玩家是个体，不是门派。
关系是核心玩法，不是支线奖励。
婚姻是承诺、牵挂和风险，不是属性 buff。
世界通过经济、民生、势力、犯罪、执法和传闻持续演化。
群架必须可怕，人数优势必须被尊重。
邪道可走，但短期收益高、中长期压力大、稳定收益低。
逃课是正式玩法，但靠信息、准备、技能、关系和代价，不靠 bug。
LLM 负责表达、变体、NPC 文本和世界反应，不负责核心规则与数值权威。
所有核心状态变化必须经过 deterministic reducer / validator。
repo 文件是长期记忆，聊天上下文只是临时工作台。
```


---

<!-- Source: 01_PRD.md -->

# PRD：像素武侠开放世界 RPG《行者江湖》

版本：v0.1  
状态：Phase 0 产品需求 anchor

---

## 1. 产品定位

《行者江湖》是一款个人向、像素风、可长期 farm/grind 的武侠开放世界 RPG。玩家扮演一名没有固定门派身份约束的“行者”，在由 **world tile + local cell map** 组成的江湖中移动、探索、刷资源、学习武学、研究 build、挑战强敌、结交 NPC、恋爱成婚、卷入派系、体验民间疾苦、行侠仗义或冷眼旁观，也可以走偷学、潜入、邪道、劫掠等高风险路线，并承担经济、关系、官府追捕和世界演化的后果。

项目长期目标是形成一个可玩数百小时的武侠沙盒刷子 RPG，但开发方式必须采用 divide and conquer：多个可独立运行的 lab / prototype，逐步沉淀 reusable 组件、数据、资产与工程规范。

---

## 2. 目标用户

### 2.1 核心用户

玩家画像：

```text
喜欢武侠题材。
喜欢刷装备、刷技能、刷材料、刷隐藏内容。
喜欢研究 build、机制、boss、逃课路线。
喜欢开放世界里的秘密、线索、彩蛋、非线性流程。
喜欢 NPC 互动、友情、恋爱、婚姻、人生选择。
能接受像素风、数值系统、复杂机制。
愿意在通勤、碎片时间进行 farm/grind。
```

### 2.2 非目标用户

```text
只想要线性剧情体验的玩家。
只想要轻度休闲点击收菜的玩家。
不能接受失败、追捕、关系破裂、长期代价的玩家。
不能接受像素风或半程序生成内容的玩家。
```

---

## 3. 核心体验目标

### 3.1 玩家幻想

```text
我不是门派掌门，而是一个人行走江湖。
我可以结识同道，也可以独来独往。
我可以入世行侠，也可以出世隐修。
我可以救人，也可以旁观。
我可以恋爱成婚，也可以浪迹天涯。
我可以偷学后期武学，但世界会记住这件事。
我可以作恶，但官府、朋友、市场、民间都会反噬我。
我可以被群殴压制，也可以靠地形、轻功、准备和人情逃出生天。
```

### 3.2 核心情绪

```text
探索感：不知道下一个 tile 里有什么。
目标感：我这次出行是为了刷某个 build 拼图。
研究感：这个 boss / 围捕战需要针对性打法。
代价感：我偷了强物，但后续麻烦来了。
牵挂感：朋友、恋人、配偶会记住我做过什么。
成就感：我通过准备、信息和选择改变了局面。
世界感：经济、民生、势力、通缉、传闻都在演化。
```

---

## 4. 产品支柱

### 支柱 A：个体江湖人生

玩家核心身份是“行者”，不是门派掌门。成长来自武学、装备、关系、名声、罪行、心境、知识、财富和选择。

### 支柱 B：可长期 farm/grind 的刷子循环

出行、搜刮、战斗、采集、偷窃、撤离、复盘、修炼、再出行。farm 必须服务于 build、boss、关系、故事、逃课路线和经济目标，而不是单纯堆数字。

### 支柱 C：buildcraft 与机制 boss

战斗应支持多流派、多标签联动、多目标战斗、群架压制、逃跑胜利、boss 机制题。玩家可以通过准备与研究低战力破局。

### 支柱 D：world tile + local cell 开放世界

大地图决定路线、风险、势力、传闻、追捕、经济、天气、时间；子地图决定战斗、搜刮、NPC、隐藏、潜入、撤离。

### 支柱 E：关系、友情、恋爱、婚姻

NPC 不是功能按钮。关系由信任、亲近、敬重、吸引、安全感、亏欠、怨恨、恐惧等多维状态组成。婚姻是人生绑定、牵挂、责任、共同生活和风险，不是简单 buff。

### 支柱 F：邪道可行但不稳定

偷学、潜入、劫掠、暗杀、销赃等路线允许存在，但通过证据、通缉、经济压缩、商店拒售、黑市压价、朋友决裂、锦衣卫围捕等机制形成中长期代价。

### 支柱 G：世界模拟与经济演化

世界不是静态副本列表。tile、势力、民生、物价、资源、贸易、匪患、官府、黑市、NPC 日程、传闻都应以可抽象、可配置、可插拔的模块演化。

### 支柱 H：LLM agent 作为表达与动态层

LLM 用于对话、书信、传闻、战报、关系演出、世界反应；不能直接决定奖励、数值、婚姻状态、核心剧情、boss 机制、地图关键结构。

---

## 5. 核心用户故事

### 5.1 出行与 farm

```text
作为玩家，我想选择一个 world tile 出行，在 local map 中刷材料、找线索、搜刮、战斗，然后安全撤离。
作为玩家，我想为了某个 boss 或 build 主动刷特定地点，而不是无脑刷经验。
作为玩家，我想一次通勤能完成一次 5-20 分钟的出行，也能随时暂停。
```

### 5.2 build 与 boss

```text
作为玩家，我想通过装备、武学、奇物、状态、轻功、暗器、毒术、关系支援构建不同打法。
作为玩家，我想 boss 是机制题，而不是血牛。
作为玩家，我想失败后知道“我可以换什么策略”。
```

### 5.3 开放世界与隐藏

```text
作为玩家，我想通过传闻、地图、NPC、偷账本、观察、冷眼旁观来获得隐藏线索。
作为玩家，我想提前进入高危区域，偷到后期装备或武学，但承担后果。
作为玩家，我想同一个事件有战斗、调查、潜入、交涉、旁观、邪道、人情等多种解法。
```

### 5.4 关系与婚姻

```text
作为玩家，我想 NPC 记住我做过的事。
作为玩家，我想朋友会帮我，也会因价值冲突失望或决裂。
作为玩家，我想恋爱/婚姻是共同经历和承诺，而不是送礼满条。
作为玩家，我想伴侣会被我的通缉、邪道、敌人、隐居选择牵连。
```

### 5.5 犯罪与执法

```text
作为玩家，我想偷盗、邪道、劫掠是可玩路线。
作为玩家，我想这些路线短期收益高，但中长期受证据、通缉、黑市压价、官府围捕和关系损害制约。
作为玩家，我想六扇门/锦衣卫群捕不是刷怪，而是封路、捕网、弩阵、增援、盘查、封城的系统压力。
```

### 5.6 世界模拟与经济

```text
作为玩家，我想我的行为影响商路、物价、民生、匪患、官府压力、传闻。
作为玩家，我想经济系统不是纯商店价格，而是资源来源、运输风险、供需、势力、黑市、犯罪热度共同作用。
作为开发者，我想先用轻量抽象实现世界演化，以后可插拔扩展。
```

---

## 6. 范围规划

### 6.1 Phase 0 范围

Phase 0 不做完整游戏，只做“项目宪法 + 技术/设计协议 + 初始 lab 规划”。

产物：

```text
vision anchor 文档
PRD
玩法概念文档
操作/UX 文档
世界 tile/local cell 设计文档
经济与世界模拟文档
工程原则文档
Phase 0 计划
session protocol
module contracts
数据/schema/ID/tag 规范
清河县 vertical slice 规格草案
```

### 6.2 第一可玩切片范围

```text
地区：清河县
大地图：20x20 world tiles
重点 local maps：约 8-12 个
NPC：3-5 个重要 NPC
关系线：友情、恋爱早期、价值冲突、同行
战斗：个人战、群架、boss、逃脱
经济：轻量供需、商路、黑市、赃物、民生
执法：六扇门立案、通缉、围捕、锦衣卫高压事件原型
LLM：可选；先用 mock，再接文本生成
```

---

## 7. 非目标

短期内不做：

```text
无缝开放世界。
大规模门派经营。
完整多人联机。
商业化抽卡/付费系统。
一开始就做完整 LLM 自主世界。
一开始就做完整 Android 发布链。
数百个 NPC 全部自由对话。
全部内容程序生成。
LLM 直接生成强装备、boss、核心剧情和数值。
```

长期也应谨慎对待：

```text
过度扩大地图面积但缺少密度。
把关系系统做成送礼刷条。
把邪道做成最优刷钱路线。
把官府做成可反复刷的怪物资源点。
```

---

## 8. 成功标准

### 8.1 核心乐趣验证

第一可玩切片应证明：

```text
我为了打一个 boss，愿意去刷一个地点、找一条线索、换一套 build、尝试一个逃课方案。
我偷到好东西后，确实感到收益与后果并存。
我被围捕时，不想硬杀光，而是认真考虑逃跑、地形、关系接应。
我和 NPC 的关系不是菜单数值，而是真会影响选择。
我能从大地图路线、地方经济、传闻变化中感到世界在运转。
```

### 8.2 工程成功标准

```text
每个核心模块都有独立 lab 或测试场景。
核心状态变化 deterministic、可复现、可测试。
所有随机通过统一 RNG。
关键内容数据化，不硬编码在脚本里。
每个 AI coding session 有 handoff。
主游戏 skeleton 始终可运行。
```


---

<!-- Source: 02_CONCEPT_AND_VISION.md -->

# 概念与 Vision Anchor

版本：v0.1

---

## 1. 核心概念

工作标题：**《行者江湖》**  
占位副标题：**一个人走江湖，世界记得你。**

这不是门派经营游戏，而是 **个体江湖人生模拟 + 武侠刷子 RPG + 高自由开放世界 + 动态关系网 + 轻量世界经济模拟**。

玩家不是掌门，不是天命救世主，不必绑定正邪阵营。玩家是一个“行者”：

```text
可以入世，也可以出世。
可以行侠，也可以旁观。
可以结识同好，也可以孤身远行。
可以恋爱成婚，也可以相忘江湖。
可以偷学后期武功，也可以因一念贪心被追捕半生。
可以在派系夹缝里游走，也可以被群殴打到认清江湖不是单挑擂台。
```

---

## 2. 设计源流与差异化

### 2.1 借鉴的体验类型

```text
RimWorld：world tile 上的宏观状态、旅行、事件、局部地图展开。
Stoneshard：传闻、地牢、非等级锁、高危探索、地图信息门槛。
ZERO Sievert：出行、搜刮、撤离、复盘的 extraction loop。
武侠 RPG：功法、奇遇、江湖恩怨、正邪、官府、民间疾苦。
自走棋/魔塔：build、资源压力、自动/半自动战斗验证。
关系模拟：友情、恋爱、婚姻、共同经历、价值冲突。
```

### 2.2 必须原创化的部分

项目不复刻任何具体游戏表达，不使用既有 IP 的角色、门派、剧情、图标、UI、技能名、文本、数值。保留的是抽象结构与情感目标：

```text
武侠题材
个人成长
刷子循环
高自由开放世界
构筑研究
隐藏路线
关系牵挂
邪道代价
官府追捕
世界模拟
```

---

## 3. 世界观基调

### 3.1 江湖不是单独存在的武林

江湖、官府、商路、村镇、黑市、流民、门派、邪道、隐士共同构成世界。

```text
武林高手不是唯一力量。
商会控制货流。
官府控制合法性。
六扇门处理案件。
锦衣卫处理越界之人。
村镇承受匪患、粮价、疫病和压迫。
黑市在秩序裂缝中生长。
隐士与禁地保留旧时代秘密。
```

### 3.2 世界不围着玩家转，但会记住玩家

玩家行为应该改变世界，但不应让世界失去自律：

```text
玩家不护镖，商路可能继续恶化。
玩家冷眼旁观，某些 NPC 会死或离开。
玩家剿匪，匪患下降，但残党可能报复。
玩家劫掠，短期获利，但地方经济和执法压力改变。
玩家偷禁武，相关派系追查，官府立案，黑市压价。
```

---

## 4. 主体幻想：行者

“行者”不是职业，而是玩家行为逐渐形成的身份。

可能的人生路径：

```text
游侠：重义名、救人、惹麻烦、朋友多、仇家多。
浪人：重自由、刷武学、少牵挂、可随时离开。
隐士：重心境、秘境、自然、出世路线、少入城镇。
官府线人：合法资源多，但受秩序约束。
邪客：短期收益高，长期通缉、孤立、黑市依赖。
商旅护卫：经济、人脉、路线安全、贸易利润。
医者/毒师：民生、救人、毒术、价值冲突。
冷眼者：情报多、牵连少，但错过救人和关系。
情义之人：朋友、恋人、配偶、承诺驱动剧情。
```

系统不要求玩家开局选定路线，而是通过行为标签逐渐识别：

```text
行侠 / 冷血 / 守信 / 背信 / 嗜杀 / 仁厚 / 贪财 / 避世 / 风流 / 专情 / 毒名 / 官府线人 / 黑道贵客 / 民间恩人 / 被通缉者
```

---

## 5. 关系与婚姻的 vision

### 5.1 关系不是好感度条

每个重要 NPC 应有多维关系：

```text
亲近：愿不愿意与你私下相处。
信任：相不相信你会守诺。
敬重：是否认可你的能力和人格。
吸引：是否存在恋爱可能。
安全感：和你在一起是否安心。
亏欠：是否欠你人情。
怨恨：是否记仇。
恐惧：是否害怕你。
价值认同：是否认可你的道路。
```

这允许复杂关系：

```text
敬重高、亲近低：把你当强者，不是朋友。
亲近高、信任低：喜欢你，但觉得你不可靠。
信任高、吸引低：知己，不恋爱。
吸引高、价值冲突高：爱你，但无法接受你的路。
恐惧高、亏欠高：会帮你，但关系不健康。
```

### 5.2 婚姻是人生绑定

婚姻不是“送礼满条后解锁 buff”。婚姻应包含：

```text
共同居所
共同财产
同行与分居
生活事件
战斗合击
被仇家牵连
被通缉牵连
价值冲突
照顾伤病
信件与重逢
结局变化
```

婚姻对象必须有自己的目标、价值观、底线、亲友、恐惧和可改变的命运。

---

## 6. 群架美学

项目必须尊重人数优势：

```text
1v1 是江湖较量。
1v3 是危险局面。
1v6 是压迫，不能硬刚。
锦衣卫/六扇门不是强怪列表，而是封位、捕网、弩阵、增援、追踪、封城的系统力量。
```

高手可以破群架，但不是因为数值碾压，而是因为：

```text
地形卡位
轻功脱离
烟雾断视野
毒雾逼散
先杀弩手/捕网手
利用夜雨天气
提前找接应
伪装绕过
丢弃赃物
制造骚乱
从隐藏出口逃离
```

---

## 7. 邪道与逃课

游戏允许：

```text
偷学后期武学
夜探藏经阁
劫镖
销赃
开锁
易容
潜入
毒药
嫁祸
杀人灭口
提前进入高危区域
```

但邪道必须满足：

```text
短期收益高
中期压力大
长期收益不稳定
普通玩家无脑作恶会越玩越窄
高手/老手/特定 build 才能驾驭邪道路线
```

惩罚不是简单扣善恶值，而是后果网络：

```text
谁知道？
谁受害？
谁受益？
谁记住？
谁传播？
谁追查？
谁因此改变经济和关系？
```

---

## 8. 世界模拟 vision

世界由多个松耦合 simulation layer 组成：

```text
WorldTileSim：地形、路线、天气、传闻、危险、资源。
EconomySim：产出、消费、价格、贸易、黑市、供需。
FactionSim：势力目标、冲突、巡逻、扩张、交易。
LawSim：犯罪、证据、热度、追捕、封城、锦衣卫。
NpcLifeSim：日程、关系、迁移、命运。
RumorSim：信息如何产生、传播、扭曲、过期。
StorySim：主线/支线节点、线索门槛、后果。
AgentLayer：文本表达、对话、传闻、书信、战报。
```

每个 layer 可先极简实现，后续 plug-and-play 扩展。

---

## 9. 风格方向

### 9.1 美术

```text
像素风
低分辨率内部渲染
world map 使用抽象 tile icon
local map 使用高密度地形和交互物
战斗强调位置、包围、地形和状态图标
UI 有江湖手札、地图、告示、书信、账本、通缉文书感
```

### 9.2 叙事语气

```text
克制、江湖气、带生活质感。
不堆网络梗。
不全员谜语人。
民间疾苦要具体，不要空喊。
感情线要有共同经历和价值冲突，不要纯甜宠。
邪道线要有诱惑，也要有孤立和反噬。
```

---

## 10. Vision 防漂移清单

每加入一个新功能，问：

```text
它是否强化“个体行者”而不是把玩家推回门派经营？
它是否能服务 farm/build/探索/关系/世界后果中的至少一个？
它是否有明确代价或约束？
它是否可以模块化实现？
它是否能被数据配置，而不是硬编码？
它是否能离线运行，LLM 只是增强？
它是否让世界更像在运转，而不是堆菜单？
```


---

<!-- Source: 03_GAMEPLAY_DESIGN.md -->

# 玩法设计文档

版本：v0.1

---

## 1. 核心循环总览

```text
选择人生目标 / 当前短期目标
  ↓
查看地图、传闻、关系、通缉、经济状态
  ↓
选择出行路线和准备物资
  ↓
进入 world tile 展开的 local cell map
  ↓
探索、战斗、采集、搜刮、潜入、交涉、救人、旁观、逃跑
  ↓
撤离或被迫中断
  ↓
复盘：掉落、伤势、证据、关系、传闻、经济、民生变化
  ↓
修炼、交易、疗伤、整理 build、处理 NPC 关系
  ↓
进入下一次出行或推进故事
```

---

## 2. 时间尺度

### 30 秒循环

```text
查看传闻
查看目标追踪
收信/读告示
整理掉落
派遣/取消一次短行动
保存退出
```

### 3-8 分钟循环

```text
一次短出行
刷一批材料
打一场遭遇
找一个线索
潜入一个小 POI
```

### 15-30 分钟循环

```text
一次完整 local map 探索
一次 boss/精英尝试
一次追捕/逃亡事件
一次关系事件链
```

### 数小时循环

```text
解决一个地区事件
打通一个隐藏路线
完成一个 build 拼图
推进一个 NPC 关系阶段
改变一个 tile / 村镇 / 势力状态
```

### 数十到数百小时循环

```text
多路线人生
多结局
多个地区
多个 build
隐藏秘境
婚姻/友情/仇敌长期后果
经济和势力演化
二周目/高难挑战
```

---

## 3. 出行 / Extraction Loop

一次出行由五步组成：

```text
准备 → 路线 → 行动 → 撤离 → 复盘
```

### 3.1 准备

玩家选择：

```text
同行者：独行 / 朋友 / 恋人 / 临时盟友
装备：武器、防具、奇物、药物、暗器、工具
目标：材料、武学、情报、救人、偷窃、boss、贸易、躲藏
策略：正面、潜行、交涉、旁观、逃跑优先
风险：是否携带赃物、是否处于通缉、是否夜行
```

### 3.2 路线

world tile 层决定：

```text
耗时
口粮/体力消耗
天气
官府盘查
山贼伏击
商队机会
隐藏入口发现概率
同行 NPC 事件
```

### 3.3 行动

local map 层承载：

```text
战斗
潜行
搜刮
采集
NPC 对话
线索调查
打开箱子
破解机关
偷窃
救援
boss
群捕
撤离
```

### 3.4 撤离

撤离不是无脑按钮。可选：

```text
原路返回
绕路撤离
隐藏出口
船只撤离
朋友接应
丢弃赃物换取放行
硬闯封锁
投降
躲藏到天亮
```

### 3.5 复盘

系统结算：

```text
掉落和资源
伤势、内伤、疲劳
装备损耗
证据、目击者、通缉热度
NPC 关系变化
地方经济变化
tile 状态变化
传闻传播
世界 tick
```

---

## 4. Farm / Grind 设计

### 4.1 Farm 必须是目标驱动

错误方向：

```text
刷经验 → 数值变大 → 继续刷经验
```

目标方向：

```text
为了打毒蛊师 → 刷毒抗、净化、爆发技能。
为了偷藏经阁 → 刷轻功、易容、开锁、夜行衣。
为了对抗锦衣卫群捕 → 刷烟雾、解网、地形技能、逃跑路线。
为了追求某 NPC → 刷共同事件线索、信物、帮其解决困境。
为了走商旅路线 → 刷路引、人脉、货源、护镖声望。
```

### 4.2 掉落结构

每个关键资源至少有三种获取方式：

```text
随机掉落
保底兑换
隐藏路线 / 支线 / 偷取 / 交易直接获得
```

重复掉落可转化为：

```text
熟练度
参悟点
残页合成
交易筹码
黑市抵押
装备分解材料
关系礼物，但不是万能送礼系统
```

### 4.3 刷图地点设计模板

```text
地点名：毒蛇谷
常规收益：药材、蛇胆、毒抗经验
稀有收益：毒掌残页、避毒珠碎片
隐藏收益：蛊师洞口、药女支线线索
风险：中毒、夜间蛇群、雨天泥地
对应 build：毒掌流、抗毒流、医毒路线
社会后果：大量采药可能影响村镇药价
```

---

## 5. Buildcraft

### 5.1 角色 build 来源

```text
武学：外功、内功、轻功、奇术、阵势/身法。
装备：武器、防具、饰物、暗器、奇物。
状态：伤势、内伤、毒、心境、通缉压力。
关系：同伴合击、朋友接应、恋人治疗、仇敌干扰。
经济：能否买到药、能否销赃、能否雇人。
地图信息：知道隐藏入口/路线本身就是 build。
```

### 5.2 典型流派

```text
轻功潜入流：避战、偷取、逃脱、夜行。
毒掌拖回合流：持续伤害、削弱、抗毒。
破甲刀流：对高防 boss，快速破盾破甲。
反击护体流：应对多段攻击，但怕捕网和内伤。
暗器控制流：打断弩手/捕网手，适合突围。
官府制服流：非致命控制、抓捕、合法收益。
邪道禁武流：强但高暴露、高追查、高副作用。
隐士心法流：慢成长、高心境、少社交、多秘境。
```

### 5.3 Tag 原则

尽量用少量基础 tag 产生大量组合。

```text
武器 tag：剑、刀、掌、拳、暗器、棍、弩。
元素 tag：寒、阳、毒、血、雷、无相。
战术 tag：破甲、控制、反击、连击、蓄势、斩杀、护体、逃脱。
世界 tag：夜行、官府、黑市、山林、城镇、禁地。
关系 tag：守信、背信、仁厚、冷血、专情、风流。
经济 tag：赃物、粮食、药材、铁器、奢侈、禁品。
```

---

## 6. 战斗设计

### 6.1 战斗目标不只有杀光

```text
击败
制服
逃脱
夺物
护送
拖延
救人
刺杀
潜入后撤离
保护同伴
撑到援军
```

### 6.2 群架规则

群架难打的系统来源：

```text
行动经济：敌人多，回合行动次数多。
包围：被多人邻接时闪避、防御、逃跑下降。
夹击：两侧攻击提高命中/暴击。
压制：连续受击降低下回合速度或行动点。
捕网：禁用轻功。
弩阵：开阔地远程压制。
锁链：拉回试图逃跑的目标。
增援：拖得越久敌人越多。
疲劳：连续战斗和逃亡损耗状态。
```

反制手段：

```text
窄巷卡位
屋顶轻功
烟雾断视野
毒雾逼散
先杀弩手/捕网手
引敌分散
伪装避战
利用雨夜
朋友接应
丢弃赃物
```

### 6.3 Boss 设计原则

Boss 是机制题，不是血牛。

每个 boss 至少有：

```text
核心机制
明显但需发现的弱点
一种正面打法
一种 build 针对打法
一种逃课/削弱/绕过方案
一种世界后果
```

例：黑风寨主

```text
机制：流血斩杀、召唤小弟、血低狂暴。
弱点：怕控制、怕破甲、依赖重刀。
正面：刷抗流血、治疗、破甲。
build：毒掌拖死、控制打断狂暴。
逃课：夜潜偷刀、烧粮仓、收买二当家。
后果：硬杀山寨残党报复；收编山贼改变黑市；偷刀引发追杀。
```

---

## 7. 关系玩法

### 7.1 NPC 关系向量

```text
closeness 亲近
trust 信任
respect 敬重
attraction 吸引
safety 安全感
debt 亏欠
resentment 怨恨
fear 恐惧
value_alignment 价值认同
commitment 承诺
```

### 7.2 共同经历

关系推进来自：

```text
同行
救人
一起逃亡
共同战斗
守秘密
替对方承担代价
价值选择一致
价值选择冲突后修复
长期不见后的重逢
婚后生活事件
```

### 7.3 婚姻玩法

婚姻包含：

```text
共同居所
同行/分居
共同财产
共同敌人
被通缉牵连
伤病照顾
战斗合击
生活事件
价值冲突
结局变化
```

婚姻不一定是最优，但必须有重量。

---

## 8. 犯罪、邪道、执法

### 8.1 犯罪维度

```text
crime_severity：罪行严重度
proof_strength：证据强度
public_awareness：知名度/传播度
law_heat：执法热度
faction_grudge：受害势力记仇
contraband_value：赃物价值
```

### 8.2 六扇门与锦衣卫

六扇门：

```text
查案、盘查、通缉、追踪、悬赏、地方围捕。
```

锦衣卫：

```text
处理越界事件：杀官、劫密件、禁武、屠杀、反复逃脱、主线机密。
通过封城、弩阵、捕网、线人、高手小队、增援压制玩家。
```

### 8.3 邪道收益曲线

```text
短期：高收益、高刺激、提前拿强物。
中期：通缉、销赃、关系、市场、伤病成本上升。
长期：收益不稳定、活动空间缩小、高手追捕、朋友/伴侣冲突。
高玩：可通过准备、人情、路线、易容、黑市、轻功、地形把风险转化为玩法。
```

---

## 9. 经济与世界反馈进入玩法

玩家行为应影响经济：

```text
护镖成功 → 商路安全上升 → 城镇物价下降 → 商会信任提高。
劫镖频繁 → 商路中断 → 药材/铁器涨价 → 六扇门巡逻增强。
大量采药 → 药价短期下降，但资源恢复变慢。
屠匪 → 山贼装备供给下降，黑市某些货源减少。
疫病未处理 → 村镇劳力下降，粮价上升，流民增加。
```

这些反馈不必一开始复杂，但必须从架构上允许。


---

<!-- Source: 04_WORLD_TILE_LOCAL_CELL.md -->

# World Tile + Local Cell 开放世界文档

版本：v0.1

---

## 1. 地图范式

采用三层地图：

```text
第一层：World Grid / 江湖大地图
第二层：Local Cell Map / 局部探索地图
第三层：Micro Scene / 室内或特殊小场景
```

大地图负责：

```text
路线
地形
天气
时间
势力范围
商路
传闻
危险度
匪患
官府热度
资源恢复
经济流动
NPC 大致位置
追捕/封锁
隐藏 POI 的发现状态
```

局部地图负责：

```text
移动
战斗
搜刮
潜行
采集
对话
隐藏入口
线索
巡逻
撤离
围捕
boss
```

微型场景负责：

```text
客栈房间
民宅
地窖
藏经阁
黑市暗室
山洞深处
锦衣卫临时据点
婚后居所
```

---

## 2. WorldTileState 初始结构

```json
{
  "id": "tile.qinghe.bamboo_road",
  "name": "竹林道",
  "coords": [12, 8],
  "terrain": "bamboo_forest",
  "tags": ["roadside", "ambush_prone", "snake_habitat", "night_danger"],
  "owner_faction": null,
  "nearby_factions": ["faction.black_wind", "faction.six_doors"],
  "danger_tier": 2,
  "law_heat": 15,
  "bandit_activity": 62,
  "market_access": 0,
  "resource_pools": {
    "herb": 40,
    "snake_material": 70,
    "wood": 55
  },
  "visibility": "rough",
  "known_pois": ["poi.old_tea_shed"],
  "hidden_pois": ["poi.bandit_cache", "poi.well_path"],
  "encounter_tables": ["enc.road_bandits", "enc.injured_traveler", "enc.six_doors_patrol"],
  "loot_tables": ["loot.bamboo_common", "loot.snake_materials"],
  "travel_cost": 2,
  "local_seed": 91827364,
  "persistent_deltas": [],
  "respawn_day": 37
}
```

---

## 3. LocalMapSpec 初始结构

```json
{
  "map_id": "local.tile.qinghe.bamboo_road.day35.night.rain",
  "source_world_tile": "tile.qinghe.bamboo_road",
  "map_type": "road_forest",
  "size": [96, 96],
  "entry_context": {
    "time_of_day": "night",
    "weather": "rain",
    "player_law_heat": 48,
    "active_rumors": ["rumor.bandit_cache_seen"],
    "companions": ["npc.lin_wan"]
  },
  "anchors": [
    "main_road_west_east",
    "dense_bamboo_grove",
    "small_creek",
    "bandit_ambush_site"
  ],
  "exits": ["west_road", "east_road", "north_hill_path", "hidden_well"],
  "poi_instances": [],
  "encounters": [],
  "loot_containers": [],
  "evidence": []
}
```

---

## 4. Tile 可见度

```text
unknown：未知，只有雾。
rough：粗知，知道大概地形。
known：明知，知道名称、危险、主要路线。
insight：洞悉，知道隐藏入口、特殊时间、巡逻规律或秘密。
```

提升方式：

```text
购买地图
听传闻
问 NPC
爬高侦察
跟踪商队
偷账本
救人
冷眼旁观积累情报
恋人/朋友透露
完成支线
```

---

## 5. Local map 生成 pipeline

```text
输入：WorldTileState + EntryContext + Seed
  ↓
选择 map_archetype
  ↓
铺基础地形
  ↓
生成主路径、河流、山势、墙体
  ↓
stamp 必选 prefab
  ↓
stamp 可选 prefab
  ↓
stamp 隐藏 prefab
  ↓
生成巡逻路线
  ↓
生成 loot、采集点、容器
  ↓
放置 NPC / 敌人 / 动物
  ↓
放置线索、证据、可交互物
  ↓
放置出口/撤离点
  ↓
应用 persistent deltas
```

---

## 6. 地图类型与玩法承诺

| Tile 类型 | 核心玩法 | 典型收益 | 典型风险 | 隐藏/逃课 |
|---|---|---|---|---|
| 城镇 | 社交、交易、官府、客栈、婚恋 | 情报、人脉、买卖 | 盘查、举报、封城 | 黑市暗门、民宅藏身 |
| 官道 | 商队、巡逻、劫镖、盘查 | 银两、声望、路引 | 伏击、官府 | 假路引、夜间绕路 |
| 山林 | 采药、野兽、隐士、山贼 | 药材、轻功、奇遇 | 迷路、中毒、伏击 | 山洞、隐士小径 |
| 村落 | 民生、疫病、债务、线人 | 人情、传闻、医术 | 牵连、贫困、匪患 | 民宅暗格、藏人 |
| 废墟 | 旧案、机关、宝物 | 装备、账本、旧信 | 陷阱、鬼怪传闻 | 地下室、密道 |
| 寺观外围 | 潜入、切磋、规矩 | 心法、名声 | 被认出、追查 | 送柴小道、侧门 |
| 山寨 | 黑市、劫掠、群战 | 刀谱、赃物 | 围攻、报复 | 后山潜入、烧粮仓 |
| 渡口 | 船、走私、逃亡 | 运输、黑货 | 封锁、水匪 | 暗船、夜渡 |
| 禁地 | 高危、高收益、boss | 秘宝、后期武学 | 重伤、失踪 | 高轻功越级进入 |
| 官府据点 | 案件、救人、潜入 | 证据、合法身份 | 围捕、审问 | 劫狱、伪装 |

---

## 7. Persistent Delta 策略

不要保存所有 local map tile。保存：

```text
world tile 长期状态
seed
已发现/已解锁 POI
打开过的箱子
杀死或逃跑的精英
烧毁/破坏的重要对象
尸体、血迹、证据及腐烂时间
被封锁的出口
玩家留下的藏物
主线/婚后/特殊居所完整场景状态
```

普通地图由 seed + context 重新生成。

---

## 8. 与执法系统联动

高 law_heat 的 tile 变化：

```text
更多巡逻
更多盘查
出口被封
路障出现
弩手占高点
捕网手守窄口
线人出现
客栈查房
黑市暂时关闭或涨价
```

锦衣卫围捕地图：

```text
目标：逃离，不是杀光。
敌人：刀盾、弩手、捕网、锁链、百户高手。
环境：封路、屋顶、暗巷、水渠、民宅、隐藏出口。
选择：硬杀、弃赃、接应、躲藏、挟持、投降、夜渡。
```

---

## 9. 与经济系统联动

world tile 应承载经济状态：

```text
resource_pools：当地资源存量。
production_tags：产出类型。
consumption_tags：需求类型。
trade_routes：商路连接。
route_risk：运输风险。
market_access：市场连接程度。
black_market_presence：黑市强度。
price_modifiers：临时价格修正。
```

local map 行为会改变 world tile：

```text
采药过度 → herb_pool 下降。
护镖成功 → route_risk 下降。
劫镖 → route_risk 上升，商会敌意上升。
杀掉山贼精英 → bandit_activity 下降。
封城 → market_access 下降，城内物价上升。
```


---

<!-- Source: 05_ECONOMY_AND_WORLD_SIM.md -->

# 经济系统与世界模拟文档

版本：v0.1

---

## 1. 设计目标

经济系统不是单纯商店买卖，而是让“世界在运转”的关键层。

目标：

```text
让玩家行为影响物价、供应、商路、黑市、民生和势力。
让 farm/grind 的资源有来源、流向、稀缺和代价。
让邪道收益被经济机制压缩，而不是只靠战斗惩罚。
让 world tile 有演化：资源恢复、匪患、封锁、贸易、疫病、流民。
让系统从轻量抽象开始，后续模块化扩展。
```

非目标：

```text
一开始做复杂宏观经济模拟。
逐个 NPC 真实生产消费。
所有商品都完整供应链。
让玩家变成经营模拟主角。
```

---

## 2. 核心原则

```text
Abstraction first：先抽象资源流，不追求现实细节。
Layered simulation：经济、民生、执法、势力可分层 tick。
Loose-coupled：模块通过 GameEvent / WorldDelta 交互。
Plug-and-play：每个模拟器可开关、替换、降级。
Configurable：价格、产出、消耗、恢复、事件概率都数据化。
Deterministic：同 seed、同状态、同输入得到同结果。
Efficient：只模拟活跃区域和摘要状态，不模拟每个个体。
Explainable：玩家能理解“为什么涨价/封锁/缺药”。
```

---

## 3. 经济抽象层级

### 3.1 商品类别，而非一开始做每件物品经济

先用 commodity group：

```text
food：粮食
herb：药材
medicine：成药
iron：铁材
weapon：兵器
cloth：布料
luxury：奢侈品
horse：马匹/运输力
information：情报
contraband：赃物/禁品
manual：武学残页/秘籍
tool：工具/机关材料
```

具体物品挂靠 commodity：

```json
{
  "item_id": "item.snake_gall",
  "commodity": "herb",
  "tags": ["poison", "medicine", "snake_material"],
  "base_value": 18
}
```

### 3.2 地区经济状态

每个 market node / tile cluster 保存摘要：

```json
{
  "market_id": "market.qinghe_town",
  "connected_tiles": ["tile.qinghe.town", "tile.qinghe.road_east"],
  "stock_index": {
    "food": 80,
    "herb": 45,
    "medicine": 35,
    "iron": 55,
    "contraband": 10
  },
  "demand_index": {
    "food": 60,
    "herb": 70,
    "medicine": 75,
    "iron": 40,
    "contraband": 30
  },
  "route_risk": 30,
  "law_heat": 20,
  "black_market_strength": 15,
  "price_modifiers": []
}
```

---

## 4. 价格模型：轻量可解释

第一版价格公式：

```text
price = base_price
      × scarcity_multiplier
      × route_risk_multiplier
      × law_heat_multiplier
      × faction_modifier
      × relationship_modifier
      × item_condition_modifier
      × black_market_modifier
```

### 4.1 稀缺

```text
scarcity = demand_index / max(stock_index, 1)
scarcity_multiplier = clamp(0.7, 2.5, 0.8 + scarcity * 0.4)
```

### 4.2 商路风险

```text
route_risk 高 → 外来商品涨价，本地商品可能积压。
```

### 4.3 执法热度

```text
law_heat 高 → 禁品价格涨，销赃收购价下降，普通商店更谨慎。
```

### 4.4 黑市

黑市不是万能商店：

```text
black_market_strength 高 → 能买卖禁品，但价格波动大。
player_heat 高 → 黑市压价或设局。
contraband_evidence 高 → 销赃风险增加。
```

---

## 5. 经济事件与 GameEvent

经济系统只处理事件，不直接读取所有模块内部细节。

输入事件示例：

```text
TradeRouteProtected
CaravanRobbed
BanditLeaderKilled
HerbsHarvested
VillageEpidemicStarted
VillageEpidemicResolved
CityLockedDown
ContrabandSold
OfficialKilled
BlackMarketRaid
FactionWarStarted
```

输出 world delta 示例：

```text
market.qinghe.food.price +10%
market.qinghe.herb.stock -15
world_tile.bamboo_road.route_risk +20
faction.merchant.trust_player -5
law.six_doors.heat +10
rumor.spawn: “近日药价又涨了……”
```

---

## 6. 民生系统

每个村镇/地区有民生指标：

```text
security：治安
food_security：粮食安全
health：疫病/医疗
poverty：贫困
oppression：官府/豪强压迫
trade_access：商路畅通
fear：恐惧
trust_in_player：民间对玩家信任
```

玩家影响：

```text
护镖 → trade_access 上升，粮价下降。
剿匪 → security 上升，短期报复风险上升。
救灾 → health 上升，玩家资源消耗。
杀贪官 → oppression 下降，但 law_heat 上升。
劫商队 → trade_access 下降，贫困上升。
冷眼旁观 → 某些指标继续恶化，NPC 命运改变。
```

民生反馈：

```text
贫困高 → 流民、山贼招募、乞丐、卖儿卖女事件增加。
疫病高 → 药价上涨，医者 NPC 任务增加。
治安低 → 夜间伏击、商队减少、官府巡逻加强。
恐惧高 → 百姓不敢作证，或更容易举报玩家。
```

---

## 7. 资源池与恢复

world tile 可以有 resource pools：

```text
herb_pool
wood_pool
ore_pool
wildlife_pool
bandit_loot_pool
ruin_artifact_pool
```

玩家采集/刷图会消耗资源：

```text
采药过度 → herb_pool 下降，恢复变慢。
猎蛇过多 → snake_material 掉落下降，毒蛇遭遇减少。
反复刷废墟 → 普通 loot 减少，但可能引出拾荒者/黑市。
```

恢复：

```text
每日/每旬恢复一部分。
季节/天气修正。
民生/治安影响恢复。
某些 boss 或事件重置资源池。
```

---

## 8. 势力经济

势力有简化资源账户：

```text
wealth：财富
manpower：人手
influence：影响力
supply：补给
hostility：敌意
law_support：合法性/官府支持
black_market_access：黑市渠道
```

势力行为消耗/产生资源：

```text
山寨劫镖 → wealth +，merchant hostility +，law_heat +。
商会雇护卫 → wealth -，route_risk -。
六扇门加强巡逻 → manpower/supply -，law_heat coverage +。
锦衣卫封城 → law_support +，market_access -，民生压力 +。
药王谷救疫 → medicine -，民间信任 +。
```

---

## 9. 犯罪经济

邪道收益压缩机制：

```text
赃物不能按原价卖。
证据强度越高，黑市压价越狠。
玩家 heat 越高，黑市越可能设局或拒绝交易。
正规商店可能拒售、举报、涨价。
医馆不敢收治通缉犯，疗伤成本上升。
客栈可能查房，安全屋价格上升。
同行 NPC 维护成本上升，或直接离队。
```

公式示例：

```text
contraband_sell_price = base_value
  × black_market_strength_factor
  × (1 - evidence_risk_penalty)
  × (1 - player_heat_penalty)
  × relationship_with_fence_modifier
```

---

## 10. Tick 架构

### 10.1 Tick 类型

```text
TravelTick：玩家跨 tile 移动时触发。
DayTick：每日世界更新。
WeekTick：较慢的经济、势力、资源恢复。
EventTick：重大事件后局部更新。
```

### 10.2 Tick 顺序建议

```text
1. collect pending GameEvents
2. WorldTileSim applies local effects
3. EconomySim updates stock/demand/price modifiers
4. FactionSim chooses lightweight actions
5. LawSim updates heat, patrols, warrants
6. NpcLifeSim updates schedules and movements
7. RumorSim creates/propagates/decays rumors
8. StorySim checks triggers
9. AgentLayer optionally drafts text for approved events
10. commit WorldDelta to GameState
```

关键：每个 sim 输出 delta，不直接互相改状态。

---

## 11. 插件化模拟器接口

伪接口：

```gdscript
class_name SimModule

func module_id() -> String:
    return "economy"

func interested_events() -> Array[String]:
    return ["CaravanRobbed", "HerbsHarvested", "CityLockedDown"]

func tick(ctx: SimContext, state: GameState, events: Array[GameEvent]) -> Array[WorldDelta]:
    return []
```

SimContext：

```text
rng
current_day
delta_time
active_region_ids
config_registry
debug_flags
```

WorldDelta：

```text
target_path
operation: set/add/mul/append/remove
value
reason
source_module
```

这样 EconomySim、LawSim、FactionSim 可以 plug-and-play。

---

## 12. Phase 0 经济最小版本

先实现抽象，不追求完整：

```text
3 个 market：清河镇、黑市、山寨。
8 类 commodity：food/herb/medicine/iron/weapon/information/contraband/manual。
5 个经济事件：CaravanRobbed、CaravanProtected、HerbsHarvested、CityLockedDown、ContrabandSold。
价格公式第一版。
黑市销赃压价。
民生指标第一版：security、health、trade_access、poverty。
```

验收：

```text
玩家护镖后，清河镇部分物价下降或稳定。
玩家劫镖后，短期获得赃物，但销赃压价、law_heat 上升、商会敌对。
玩家大量采药后，药材库存上升/资源池下降，价格发生可解释变化。
封城后，market_access 下降，黑市价格变化，出城受限。
```

---

## 13. 经济 UI 原则

不要把公式暴露给玩家，但要解释变化：

```text
“竹林道近日不太平，药材运不进来，镇上药价涨了。”
“六扇门查得紧，黑市牙人只肯半价收这批货。”
“你护住了三趟商队，商会愿意给你正常价。”
“村里疫病未解，成药几乎卖断了。”
```

经济变化应通过：

```text
市场面板
传闻
NPC 对话
告示
账本
价格趋势小图标
world tile 状态
```


---

<!-- Source: 06_CONTROLS_AND_UX.md -->

# 操作与 UX 文档

版本：v0.1

---

## 1. 平台目标

短期：PC / Godot Editor 原型。  
中期：桌面可玩 vertical slice。  
长期：Android APK，适合通勤 farm/grind。

---

## 2. 输入方式原则

```text
核心操作必须可鼠标完成。
移动端必须可单手或少量点击完成常用 farm。
复杂信息通过 journal、filter、preset 降低负担。
战斗可以自动执行，但准备和选择必须有策略。
任何时间都应尽量能暂停/保存。
```

---

## 3. PC 操作草案

### World Map

| 操作 | 功能 |
|---|---|
| 左键 tile | 查看 tile 信息。 |
| 双击 tile / 点击“前往” | 规划路线并出发。 |
| 右键 tile | 设置目标/标记/备注。 |
| 鼠标悬停 | 显示地形、危险、传闻、势力、价格概要。 |
| WASD/方向键 | 移动画面或焦点。 |
| M | 打开/关闭地图。 |
| J | 打开日志/线索本。 |
| I | 物品栏。 |
| C | 角色面板。 |
| R | 关系面板。 |
| L | 通缉/案件面板。 |

### Local Map

| 操作 | 功能 |
|---|---|
| 左键地格 | 移动/交互。 |
| 左键对象 | 查看/拾取/对话/攻击。 |
| 右键对象 | 上下文菜单。 |
| Space | 暂停/继续。 |
| Tab | 高亮可交互对象。 |
| Shift | 显示格子/路径/危险范围。 |
| E | 互动。 |
| F | 快速拾取。 |
| X | 潜行/谨慎移动切换。 |
| Q | 快捷道具轮盘。 |
| Esc | 暂停菜单。 |

### 战斗

| 操作 | 功能 |
|---|---|
| 开战前 | 配置装备、武学、消耗品、同行策略。 |
| 战斗中 Space | 暂停/继续。 |
| 1/2/3 | 速度：1x/2x/4x。 |
| S | 跳过已知普通战斗，生成战报。 |
| T | 切换战术目标：击败/逃脱/保护/夺物。 |
| 鼠标悬停敌人 | 查看机制、状态、弱点线索。 |

---

## 4. 移动端操作草案

### 4.1 World Map

```text
单指点按：选中 tile。
双击：前往。
长按：标记/备注/查看详细信息。
双指缩放：地图缩放。
底部按钮：角色、物品、关系、日志、地图、设置。
```

### 4.2 Local Map

```text
点按地格：移动。
点按对象：互动。
长按对象：详情/上下文菜单。
双击空地：快速移动到安全路径。
底部快捷栏：药、烟雾、暗器、轻功、撤离。
右侧小按钮：暂停、速度、潜行、目标。
```

### 4.3 通勤优化

必须支持：

```text
一键继续上次目标。
一键整理掉落。
战斗加速和普通战斗跳过。
出行中随时暂停。
失败后快速重试或回滚到出行前 autosave。
目标追踪。
build 预设。
离线运行。
弱网时 LLM 文本 fallback 到模板。
```

---

## 5. 主要界面

### 5.1 主界面布局

```text
左上：当前位置、时间、天气、状态。
右上：短期目标、通缉/危险提示。
底部：主要操作栏。
左侧：日志/传闻提示。
右侧：同行 NPC 状态。
```

### 5.2 地图信息面板

显示：

```text
地形
危险
势力
已知 POI
传闻
资源
商路状态
官府热度
市场趋势
隐藏线索状态
```

信息分层：

```text
粗略：玩家初见时只显示地形和大致危险。
详细：打听/买地图后显示路线、资源、主要 POI。
洞悉：通过线索/NPC/探索显示隐藏入口、特殊时间、巡逻。
```

### 5.3 目标追踪

玩家可以设定目标：

```text
打造某装备
学习某武学
追查某线索
推进某 NPC 关系
降低通缉
准备 boss
搬家/成婚
治疗伤病
```

系统显示：

```text
需要物品/条件
当前进度
推荐地点
风险
替代路径
```

示例：

```text
目标：偷入白鹤观藏经阁
需要：轻功 60、夜行衣、开锁工具、送柴道线索
已满足：轻功 72、夜行衣
缺少：开锁工具、送柴道线索
推荐：清河黑市、茶摊传闻、沈鸦关系事件
风险：白鹤观 suspicion 30，六扇门 heat 15
```

---

## 6. Journal / 手札

手札是开放世界的核心 UX。

栏目：

```text
传闻
线索
案件
人物
关系
通缉
经济
地图备注
武学心得
隐藏入口
```

每条记录应有：

```text
来源
地点
相关 NPC/势力
可信度
过期时间
可行动目标
玩家备注
```

示例：

```text
传闻：竹林道夜里有黑衣人搬货。
来源：茶摊阿禾。
可信度：中。
关联：黑风寨、废弃镖局。
行动：夜间前往竹林道；带轻功/潜行装备。
```

---

## 7. 关系 UI

不要只显示好感数字。

建议展示：

```text
关系阶段：熟人 / 同行 / 知己 / 暧昧 / 恋人 / 伴侣 / 反目。
核心情绪：信任、亲近、敬重、吸引、安全感、怨恨。
记忆摘要：共同经历、冲突、承诺。
底线：该 NPC 不能接受的行为。
当前担忧：通缉、伤势、邪功、长期离开。
下一步可能事件：需要条件，不直接剧透。
```

---

## 8. 经济 UI

经济信息不应变成 spreadsheet，但要解释趋势。

商店显示：

```text
当前价格
趋势图标：涨/跌/平
原因提示：商路不通、缺药、封城、黑市压价、关系折扣
```

地区经济面板显示：

```text
商路：畅通/受阻/封锁
粮价：低/平/高
药价：低/平/高
黑市：无/弱/活跃/高风险
民生：治安、健康、贫困
```

---

## 9. 通缉与执法 UI

显示：

```text
本地 heat
跨地区 heat
已知罪行
证据强度
是否有画像
是否有赃物
可能执法行动：盘查/封城/围捕/锦衣卫介入
降低风险方法：销赃、易容、投案、找人情、躲藏、离境
```

不要只显示“通缉值 50”。要告诉玩家为什么危险。

---

## 10. 存档与恢复

必须支持：

```text
手动存档
出行前 autosave
local map 进入时 autosave
战斗前 autosave，可配置
移动端暂停恢复
坏档保护：多 slot / save backup
save_version 和 migration
```

---

## 11. UX 铁律

```text
隐藏内容可以难找，但不应让玩家完全无从记录。
复杂系统必须给出可解释反馈。
通勤 farm 不应要求长时间连续操作。
邪道代价必须提前有足够暗示，不能纯阴人。
战斗失败后应让玩家知道可调整方向。
NPC 关系变化必须有记忆记录，不能莫名其妙。
经济变化必须有原因提示。
```


---

<!-- Source: 07_ENGINEERING_PRINCIPLES.md -->

# 工程原则文档

版本：v0.1

---

## 1. 总目标

这是一个极大项目，必须以长期可维护、可复用、可替换、可测试为前提。原则：

```text
Divide and conquer
Modular
Plug and play
Loose-coupled
Reusable
Configurable
Deterministic
Efficient
Elegant enough, not over-engineered
```

---

## 2. Architecture North Star

```text
Data Definitions
  ↓
Deterministic Core Sim
  ↓
GameEvent / Command / WorldDelta
  ↓
Independent Simulation Modules
  ↓
Presentation Layer / UI / Animation
  ↓
Optional Agent Layer
```

核心思想：

```text
游戏状态由 reducer 修改。
系统间通过事件和 delta 通信。
UI 不持有核心逻辑。
LLM 不持有权威状态。
所有随机可复现。
所有模块能独立 lab 测试。
```

---

## 3. State-first 原则

核心状态只存在一份 canonical GameState。

```text
GameState 是事实。
UI 是 GameState 的视图。
LLM memory 是辅助，不是事实。
BattleReport / TravelReport 是事件记录，不是事实源。
```

状态变化流程：

```text
PlayerInput / AgentProposal / WorldTick
  ↓
Command
  ↓
Validator
  ↓
Reducer / Simulator
  ↓
GameState + Reports + Events
  ↓
UI / Save / Agent Context
```

---

## 4. 模块边界

模块之间禁止直接互改内部状态。推荐：

```text
CombatSystem 输出 BattleReport 和 GameEvents。
RelationshipSystem 读取相关 GameEvents，输出 RelationshipDelta。
LawSystem 读取 CrimeEvent / EvidenceEvent，输出 LawDelta。
EconomySystem 读取 TradeEvent / ResourceEvent，输出 MarketDelta。
WorldTileSystem 读取 WorldDelta，更新 tile 摘要。
AgentLayer 读取 context，输出 Proposal，由 Validator 审核。
```

---

## 5. Plug-and-play Simulation Module

每个 simulation module 应满足：

```text
可关闭：关闭后游戏仍可运行，只是少一种反馈。
可替换：轻量版可以换成复杂版。
可配置：公式、权重、阈值在数据里。
可测试：固定输入输出。
可解释：输出 delta 带 reason。
```

接口草案：

```gdscript
class_name SimModule

func module_id() -> String:
    return ""

func priority() -> int:
    return 0

func interested_events() -> Array[String]:
    return []

func tick(ctx: SimContext, state: GameState, events: Array[GameEvent]) -> Array[WorldDelta]:
    return []
```

---

## 6. Data-driven 原则

这些必须数据化：

```text
物品
武学
装备词条
掉落表
敌人模板
NPC profile
关系事件
犯罪类型
经济商品
world tile archetype
local map prefab
传闻模板
quest/clue graph
LLM intent schema
```

这些可以先硬编码原型，但沉淀前必须数据化：

```text
战斗公式
AI 行为权重
world tick 阈值
经济价格公式参数
执法响应阈值
```

---

## 7. Deterministic RNG

所有随机必须通过统一 RNG 服务。

随机种子层级：

```text
world_seed
region_seed
tile_seed
local_map_seed
encounter_seed
battle_seed
loot_seed
agent_variation_seed
```

任何随机结果必须可回放：

```text
同一 save + 同一 seed + 同一 command sequence = 同一结果。
```

---

## 8. Event / Delta 设计

### GameEvent

描述发生了什么：

```json
{
  "event_id": "evt.000123",
  "type": "CaravanRobbed",
  "day": 35,
  "location": "tile.qinghe.road_east",
  "actors": ["player"],
  "targets": ["faction.merchant"],
  "payload": {
    "loot_value": 120,
    "witnessed": true
  }
}
```

### WorldDelta

描述将如何改变状态：

```json
{
  "source_module": "economy",
  "target_path": "markets.market.qinghe_town.stock_index.food",
  "operation": "add",
  "value": -5,
  "reason": "CaravanRobbed reduced incoming supplies"
}
```

---

## 9. Validator 原则

所有外部输入必须验证：

```text
玩家 command 验证：是否可达、是否有道具、是否满足条件。
LLM proposal 验证：schema、ID、阶段、权限、奖励、文本长度、敏感动作。
数据内容验证：ID 是否存在、权重是否有效、tag 是否注册。
存档验证：版本、必需字段、迁移。
```

LLM 永远不能直接：

```text
修改 GameState
发放强奖励
决定婚姻状态
改变 boss 机制
创造核心剧情事实
删除通缉
改经济余额
```

---

## 10. Performance 原则

```text
不要模拟全世界每个 NPC 的每一步。
只模拟摘要状态和活跃区域。
local map 离开后保存 delta，不保存全部 tile。
世界 tick 分层：daily/weekly/event-driven。
动态对象用 Node，地形用 TileMapLayer。
运行时少量改 tile，避免每帧大规模改 tile data。
LLM 请求异步、可取消、可 fallback。
移动端 UI 和战斗动画可降级。
```

---

## 11. Reusable Lab 原则

每个 lab 必须：

```text
能独立运行。
有 README/SPEC/CONTRACT/HANDOFF。
有固定 demo 或测试。
有明确输入输出。
成功后沉淀到 core/package。
失败时可丢弃，不污染主游戏。
```

---

## 12. Elegance vs Over-engineering

优先做：

```text
清晰数据结构
明确 contracts
可复现模拟
少量高质量接口
可解释 debug overlay
content linter
```

不要过早做：

```text
通用 ECS 大框架
复杂依赖注入容器
过度抽象所有公式
完整宏观经济模型
全自动剧情生成器
自研脚本语言
```

原则：

```text
先写得清楚，再抽象。
先让小切片好玩，再扩大系统。
先做轻量 version，再保留替换点。
```

---

## 13. Godot 目录建议

```text
res://
  core/
    state/
    rng/
    events/
    reducer/
    validators/
  systems/
    combat/
    loot/
    world/
    local_map/
    economy/
    law/
    relationship/
    story/
    agent_bridge/
  data/
    items/
    skills/
    npcs/
    factions/
    maps/
    economy/
    quests/
  labs/
    combat_lab/
    world_tile_lab/
    local_map_lab/
    economy_lab/
    law_lab/
    relationship_lab/
  scenes/
    game_shell/
    ui/
  tools/
    debug_overlay/
    save_inspector/
    data_linter/
```

---

## 14. Anti-session-rot 原则

```text
repo 文件是长期记忆。
聊天上下文不可信。
每个 session 只做一个小任务。
每个 session 从文档开始，以 HANDOFF 结束。
每次改 contract 必须更新文档。
每次引入新 ID/tag 必须登记。
每次完成后跑测试或 demo。
长 session 不继续滚雪球，阶段性重置。
```


---

<!-- Source: 08_PHASE0_PLAN.md -->

# Phase 0 计划文档

版本：v0.1

---

## 1. Phase 0 目标

Phase 0 的目标不是写完整游戏，而是建立项目“骨架与宪法”：

```text
Vision anchor：明确到底要做什么，不做什么。
Design contracts：核心玩法和模块边界。
Engineering contracts：状态、事件、schema、RNG、save、LLM 权限。
Vibe coding protocol：每个 AI session 如何开始、约束、结束。
Repo structure：为长期拆分和沉淀做准备。
Phase 1 lab backlog：下一阶段可执行的独立课题。
```

---

## 2. Phase 0 交付物

### 必需文档

```text
PROJECT_CHARTER.md
README.md
SESSION_PROTOCOL.md
docs/design/vision.md
docs/design/prd.md
docs/design/gameplay.md
docs/design/world_tile_local_cell.md
docs/design/economy_world_sim.md
docs/design/controls_ux.md
docs/design/engineering_principles.md
docs/design/data_schema_guide.md
docs/design/qinghe_vertical_slice.md
docs/adr/0001-state-first-architecture.md
docs/adr/0002-world-tile-local-cell.md
docs/adr/0003-llm-intents-not-authority.md
docs/adr/0004-modular-sim-modules.md
docs/glossary.md
docs/ids_and_tags.md
```

### 必需 repo 结构

```text
jianghu/
  docs/
  shared/
    schemas/
    fixtures/
  godot/
    core/
    systems/
    labs/
    scenes/
    data/
  agent_server/
    schemas/
    prompts/
    validators/
    mock_llm/
  tools/
    data_linter/
    save_inspector/
  assets/
    style_guide/
    tiles/
    characters/
    icons/
```

### 必需 templates

```text
labs/_TEMPLATE/README.md
labs/_TEMPLATE/SPEC.md
labs/_TEMPLATE/CONTRACT.md
labs/_TEMPLATE/TODO.md
labs/_TEMPLATE/ACCEPTANCE_TESTS.md
labs/_TEMPLATE/HANDOFF.md
```

---

## 3. Phase 0 非目标

不做：

```text
完整战斗。
完整地图生成。
完整经济模拟。
完整 NPC 对话。
LLM 接入真实服务。
Android 导出。
大量美术资产。
完整剧情。
```

可以做少量 spike，但不能替代 Phase 0 文档与 contracts。

---

## 4. Phase 0 决策清单

### 4.1 已决定

```text
玩家核心身份：个体行者，不是门派掌门。
地图范式：world tile + local cell + micro scene。
核心循环：出行 / 搜刮 / 战斗或交涉 / 撤离 / 复盘。
关系：友情、恋爱、婚姻是核心系统。
邪道：允许，但通过经济、关系、执法、群殴追捕形成代价。
群架：必须难打，人数优势被尊重。
LLM：表达层和提案层，不是规则权威。
工程：modular、plug-and-play、loose-coupled、data-driven、deterministic。
```

### 4.2 待决定

```text
Godot 版本与语言：建议 Godot 4.x + GDScript。
战斗是 grid turn-based、semi-real-time 还是 tick-based auto battle。
local map 具体 tile 尺寸：64x64 / 96x96 / chunked。
PC 初始操作优先 mouse-only 还是 keyboard+mouse。
移动端是横屏还是竖屏。
LLM agent server 首选 Python/FastAPI 还是其他方案。
美术分辨率：16x16 / 24x24 / 32x32。
```

---

## 5. Phase 0 验收标准

Phase 0 完成时，应该能回答：

```text
这个游戏的核心幻想是什么？
玩家一分钟、十分钟、一小时、十小时分别做什么？
为什么它不是门派经营？
为什么邪道不是最优路线？
为什么群架难打？
world tile 和 local cell 如何分工？
经济系统如何轻量起步并扩展？
NPC 关系和婚姻如何不是送礼刷条？
LLM 的权限边界在哪里？
每个模块的输入输出是什么？
如何防止 vibe coding session rot？
Phase 1 第一个 lab 做什么？
```

---

## 6. Phase 1 候选 lab

按优先级：

### Lab 1：Core State & RNG

```text
CharacterState
Stats
Tags
StatusEffect
RngService
GameEvent
WorldDelta
Reducer skeleton
```

### Lab 2：Combat / Group Fight

```text
1v1, 1v3, 1v6
包围、夹击、压制、捕网、弩手、逃跑点
BattleReport
```

### Lab 3：World Tile

```text
20x20 grid
tile state
route cost
visibility
travel event
world tick skeleton
```

### Lab 4：Local Cell Map

```text
seeded local map
road forest archetype
prefab stamping
exits
loot containers
persistent delta
```

### Lab 5：Economy Sim Mini

```text
3 markets
8 commodity groups
price formula
5 economic events
black market contraband price
```

### Lab 6：Relationship Mini

```text
3 NPC profiles
relationship vector
memory records
relationship event resolver
```

---

## 7. Phase 0 工作步骤

### Step 1：建立 repo

```text
创建目录结构。
放入 Phase 0 文档。
建立 labs/_TEMPLATE。
建立 docs/adr。
建立 shared/schemas。
```

### Step 2：写项目宪法

```text
PROJECT_CHARTER.md：一句话、支柱、非目标、铁律。
SESSION_PROTOCOL.md：vibe coding 流程。
ids_and_tags.md：ID 和 tag 命名。
```

### Step 3：定义 module contracts

至少定义：

```text
Core
Combat
WorldTile
LocalMap
Loot
Economy
Law
Relationship
Story/Clue
Agent
Save
```

### Step 4：定义 data schema 初稿

```text
CharacterState
NpcProfile
ItemDef
SkillDef
WorldTileState
MarketState
CrimeRecord
RelationshipState
GameEvent
WorldDelta
AgentProposal
```

### Step 5：创建 Phase 1 backlog

把 lab 拆成 1-3 小时可完成的小任务。

示例：

```text
[core] Implement RngService with deterministic next_int/next_float.
[combat] Add surrounded modifier and golden test.
[world] Add tile visibility states and debug view.
[economy] Implement price formula for stock/demand.
[relation] Apply relationship event deltas.
```

---

## 8. Phase 0 Definition of Done

```text
所有 Phase 0 文档存在并互相一致。
每个核心模块有 CONTRACT 初稿。
所有重大设计决策有 ADR 初稿。
SESSION_PROTOCOL 可直接用于新 AI coding session。
Phase 1 backlog 至少有 20 个小任务。
清河县 vertical slice 有可执行规格。
没有把未验证的复杂系统写死到架构里。
```

---

## 9. 风险与缓解

| 风险 | 表现 | 缓解 |
|---|---|---|
| 范围爆炸 | 想一次做完整世界 | 只做 lab + skeleton，Phase 1 不做大内容 |
| session rot | AI 上下文越来越乱 | 每 session 读文档，写 HANDOFF，短任务 |
| 模块耦合 | 系统互相直接改状态 | 事件/delta/reducer/contract |
| 经济过度复杂 | 一开始模拟每个 NPC | 先用 market/commodity 摘要 |
| LLM 污染规则 | 模型乱发奖励 | schema + validator + proposal only |
| 关系系统浅 | 送礼刷条 | 关系向量 + 记忆 + 价值冲突 |
| 邪道变最优 | 偷劫收益太高 | 经济压缩 + law heat + 关系反噬 |
| 群架无压迫 | 主角无脑砍一群 | 行动经济 + 包围 + 捕网 + 增援 |
```

---

## 10. Phase 0 完成后的第一条任务建议

```text
创建 Godot 项目和 core lab。
实现 RngService、GameEvent、WorldDelta、CharacterState skeleton。
写 5 个确定性测试。
建立第一个 HANDOFF。
```


---

<!-- Source: 09_SESSION_PROTOCOL.md -->

# Vibe Coding Session Protocol

版本：v0.1

---

## 1. 目的

防止长期 AI coding 出现 session rot / context rot / scope creep。规则：

```text
聊天不是长期记忆。
repo 文件才是长期记忆。
每个 session 只做一个小任务。
每个 session 从文档开始，以 HANDOFF 结束。
```

---

## 2. Session 开始模板

```text
你是这个 repo 的实现助手。

请先阅读：
1. PROJECT_CHARTER.md
2. SESSION_PROTOCOL.md
3. docs/adr/0001-state-first-architecture.md
4. docs/ids_and_tags.md
5. labs/<module>/SPEC.md
6. labs/<module>/CONTRACT.md
7. labs/<module>/TODO.md

本次任务：
<一个非常具体的任务>

限制：
- 不要修改 <无关目录>
- 不要改变 public contract，除非同时更新 CONTRACT.md
- 不要引入新全局单例，除非 ADR 已允许
- 不要让 LLM/agent 直接修改 GameState
- 所有随机必须通过 RngService
- 所有新增 ID/tag 必须登记到 docs/ids_and_tags.md

验收：
- 运行 <测试命令或 demo 场景>
- 新增/更新测试
- 更新 labs/<module>/HANDOFF.md
- 总结改动文件、测试结果、已知问题、下次建议
```

---

## 3. 任务粒度

适合：

```text
1-3 个文件
50-300 行代码
1 个明确接口
1 个测试或 demo
1 个可回滚 commit
```

不适合：

```text
“实现开放世界”
“做完整关系系统”
“完善战斗”
“优化体验”
“接入 LLM 多 agent”
```

好的任务示例：

```text
实现 RngService.next_int/next_float/pick_weighted，并写 deterministic tests。
实现 RelationshipState.apply_event，支持 trust/closeness/respect/resentment。
实现 WorldTile visibility 状态 unknown/rough/known/insight，并在 debug UI 显示。
实现 EconomySim.price_for，输入 stock/demand/law_heat/route_risk 输出价格倍率。
实现 BattleReport 记录 surrounded/netted/escape_success 事件。
```

---

## 4. Session 结束要求

每次 session 必须更新 `HANDOFF.md`：

```text
# Handoff

日期：YYYY-MM-DD
模块：<module>
任务：<task>

## 完成内容
- ...

## 修改文件
- ...

## 如何运行
- ...

## 测试结果
- ...

## 已知问题
- ...

## 下次建议
- ...

## 不要做
- ...
```

---

## 5. Commit 规则

commit message：

```text
[module] short description
```

示例：

```text
[core] add deterministic rng service
[combat] add surrounded modifier
[economy] implement base price formula
[relation] add memory records
[world] add tile visibility states
```

commit body：

```text
Why:
What:
Tests:
Next:
```

---

## 6. Context Reset 规则

当出现以下情况，停止当前 session，写 handoff，开新 session：

```text
上下文超过一个明确任务。
AI 开始修改无关模块。
出现三次以上方向纠偏。
接口开始变得不清楚。
测试无法解释地失败。
需求发生变化。
```

---

## 7. Documentation Update 规则

必须同步更新文档的情况：

```text
改 public interface → 更新 CONTRACT.md。
改核心设计 → 更新 SPEC.md 或 ADR。
新增 ID/tag → 更新 ids_and_tags.md。
新增数据类型 → 更新 schema guide。
新增测试命令 → 更新 README/HANDOFF。
废弃功能 → 更新 TODO 和 known issues。
```

---

## 8. AI 不允许做的事

```text
把 prototype hack 直接扩散到 core。
在没有 contract 的情况下跨模块调用内部字段。
绕过 validator 修改 GameState。
把 LLM 输出当事实。
随意新增全局单例。
随意改 ID/tag 命名。
引入大型依赖而不写 ADR。
在一个 session 同时改 UI、战斗、经济、关系、地图。
```

---

## 9. 每周整理

每周结束做一次：

```text
清理 TODO
合并/关闭过期 handoff
更新 ROADMAP
跑测试
试玩 walking skeleton
记录 3 个最大风险
决定下周唯一主题
```

---

## 10. Handoff 优先级

新 session 的阅读优先级：

```text
1. PROJECT_CHARTER.md
2. 当前模块 CONTRACT.md
3. 当前模块 HANDOFF.md
4. 当前模块 TODO.md
5. 相关 ADR
6. 代码
7. 旧聊天：默认不读
```


---

<!-- Source: 10_MODULE_CONTRACTS.md -->

# 初始模块边界与 Contracts

版本：v0.1

---

## 1. Contract 总原则

```text
模块只暴露 public contract。
模块之间通过 Command / GameEvent / Report / WorldDelta 通信。
任何模块不能直接改另一个模块内部状态。
核心状态由 reducer 提交。
LLM proposal 必须经过 validator。
```

---

## 2. Core State

### 负责

```text
GameState
RngService
GameEvent
WorldDelta
Command
Reducer
SaveVersion
ID registry
Tag registry
```

### 不负责

```text
具体战斗公式
具体经济公式
具体 NPC 对话
具体地图生成
```

### 输出

```text
validated state mutation
event log
save data
```

---

## 3. Combat System

### 输入

```text
EncounterSetup
CharacterState snapshots
BattleConfig
RngSeed
```

### 输出

```text
BattleReport
CombatEvents
CharacterDelta proposals
LootEligibility
RelationshipRelevantEvents
CrimeRelevantEvents
```

### 不负责

```text
发放掉落
修改关系
修改通缉
修改经济
```

---

## 4. Loot / Build System

### 输入

```text
LootContext
DropTable
CharacterBuild
RngSeed
```

### 输出

```text
LootReport
ItemInstances
BuildTags
ResourceEvents
```

### 不负责

```text
战斗胜负
市场价格
NPC 关系
```

---

## 5. World Tile System

### 输入

```text
WorldGridState
PlayerWorldPosition
TravelCommand
WorldDelta
RngSeed
```

### 输出

```text
TravelReport
TileEntryContext
WorldTileEvents
RouteOptions
```

### 不负责

```text
local map 细节生成
战斗处理
价格公式
```

---

## 6. Local Map System

### 输入

```text
WorldTileState
TileEntryContext
LocalMapSeed
PersistentDeltas
```

### 输出

```text
LocalMapSpec
LocalMapEvents
ExitResult
PersistentDeltaUpdates
```

### 不负责

```text
世界经济 tick
NPC 关系解释
LLM 文本
```

---

## 7. Economy System

### 输入

```text
MarketState
CommodityDefs
EconomicEvents
WorldTileState summary
FactionState summary
RngSeed
```

### 输出

```text
MarketDelta
PriceQuote
EconomicRumorEvent
ResourcePoolDelta
```

### 不负责

```text
决定玩家是否犯罪
决定 NPC 是否恋爱
直接生成 local map
```

---

## 8. Law / Crime System

### 输入

```text
CrimeEvent
EvidenceEvent
WitnessEvent
PlayerHeatState
FactionLawState
WorldTileState
RngSeed
```

### 输出

```text
CrimeRecordDelta
LawHeatDelta
PatrolEvent
WarrantEvent
PursuitEncounterProposal
MarketRestrictionEvent
RelationshipRelevantEvent
```

### 不负责

```text
实际战斗模拟
价格计算
LLM 通缉文书文本
```

---

## 9. Relationship System

### 输入

```text
NpcProfile
RelationshipState
MemoryRecord
RelationshipEvent
BattleReport summary
CrimeReport summary
StoryEvent summary
```

### 输出

```text
RelationshipDelta
CompanionAvailability
RelationshipSceneTrigger
MarriageStateDelta proposal
NpcReactionEvent
```

### 不负责

```text
LLM 直接生成关系变化
战斗行为
经济价格
```

---

## 10. Story / Clue System

### 输入

```text
QuestGraph
ClueState
GameEvents
NpcStates
WorldTileStates
RelationshipStates
```

### 输出

```text
ClueReveal
QuestNodeUnlock
JournalEntry
StoryFlagDelta
AgentPromptContext
```

### 不负责

```text
自由生成核心剧情
直接发奖励
```

---

## 11. Agent Layer

### 输入

```text
ApprovedContextSummary
NpcProfile public fields
RelationshipState summary
WorldEvent summary
IntentSchema
```

### 输出

```text
DialogueDraft
RumorDraft
LetterDraft
BattleNarrationDraft
RelationshipSceneDraft
```

### 绝对不允许

```text
直接修改 GameState
直接改变关系值
直接决定结婚/分手
直接生成强物品
直接消除通缉
直接改 boss 机制
```

---

## 12. Save System

### 输入

```text
Canonical GameState
SaveVersion
MigrationRules
```

### 输出

```text
SaveFile
LoadResult
MigrationReport
ValidationErrors
```

### 原则

```text
可迁移
可校验
可备份
可恢复
不要把 LLM memory 当唯一事实
```

---

## 13. Sim Module Registry

Sim modules 注册：

```text
module_id
priority
interested_events
tick_frequency
enabled flag
config ref
```

执行顺序默认：

```text
WorldTileSim
EconomySim
FactionSim
LawSim
NpcLifeSim
RumorSim
StorySim
AgentDraftQueue
```

---

## 14. 初始接口清单

```text
RngService.pick_weighted(table)
Reducer.apply(command)
Validator.validate(command)
CombatSim.resolve(setup, seed)
LootSystem.roll(context, seed)
WorldGrid.plan_route(from, to)
WorldTick.run(day_events)
LocalMapGenerator.generate(tile_state, entry_context, seed)
EconomySim.quote_price(market_id, item_id, actor_id)
LawSim.evaluate_crime(event)
RelationshipSystem.apply_event(npc_id, event)
AgentBridge.request_draft(intent_context)
```


---

<!-- Source: 11_DATA_AND_SCHEMA_GUIDE.md -->

# 数据、Schema、ID、Tag 规范

版本：v0.1

---

## 1. ID 命名

统一格式：

```text
category.namespace.name.variant
```

示例：

```text
npc.qinghe.lin_wan
npc.qinghe.lu_qing
faction.six_doors
faction.jinyiwei
item.weapon.old_iron_sword
item.manual.white_crane_frag_01
skill.palm.cold_tan_01
tile.qinghe.bamboo_road
poi.qinghe.ruined_temple.well_path
clue.qinghe.lost_caravan.ledger
crime.theft
market.qinghe_town
commodity.herb
```

规则：

```text
ID 永不复用。
删除内容时保留 deprecated 记录。
所有新增 ID 登记到 docs/ids_and_tags.md。
引用必须可被 linter 检查。
```

---

## 2. Tag 分类

### Combat tags

```text
sword, blade, palm, fist, hidden_weapon, staff, bow
cold, yang, poison, blood, thunder, neutral
control, counter, combo, armor_break, shield, execute, escape, stealth
```

### World tags

```text
town, road, forest, mountain, river, ruin, temple, camp, forbidden, official
night_danger, ambush_prone, patrol_heavy, hidden_path, black_market
```

### Economy tags

```text
food, herb, medicine, iron, weapon, cloth, luxury, information, contraband, manual, tool
local_product, imported, illegal, scarce, bulk, perishable
```

### Relationship tags

```text
trustworthy, oath_breaker, compassionate, cruel, lawful, outlaw, loyal, flirtatious, devoted, detached
```

### Law tags

```text
theft, assault, murder, official_murder, contraband, forbidden_manual, robbery, jailbreak, evidence, witness, warrant
```

---

## 3. Core schemas 草案

### CharacterState

```json
{
  "id": "player",
  "display_name": "行者",
  "stats": {
    "hp": 100,
    "stamina": 80,
    "inner": 50,
    "attack": 12,
    "defense": 8,
    "speed": 10,
    "evasion": 5
  },
  "skills": ["skill.blade.basic_01"],
  "equipped_items": [],
  "traits": [],
  "statuses": [],
  "tags": []
}
```

### NpcProfile

```json
{
  "id": "npc.qinghe.lin_wan",
  "name": "林晚",
  "age_group": "adult",
  "faction": "faction.medicine_valley",
  "values": ["compassion", "honesty", "anti_cruelty"],
  "home_tile": "tile.qinghe.town",
  "schedule_profile": "healer_town",
  "romance_eligible": true,
  "marriage_eligible": true,
  "combat_role": "support_healer"
}
```

### RelationshipState

```json
{
  "npc_id": "npc.qinghe.lin_wan",
  "closeness": 30,
  "trust": 40,
  "respect": 25,
  "attraction": 10,
  "safety": 50,
  "debt": 0,
  "resentment": 0,
  "fear": 0,
  "value_alignment": 35,
  "stage": "acquaintance",
  "romance_state": "possible",
  "marriage_state": "none",
  "memories": []
}
```

### MemoryRecord

```json
{
  "id": "mem.0001",
  "type": "shared_event",
  "summary": "玩家在毒蛇谷救下了她的师弟。",
  "emotional_weight": 8,
  "day": 23,
  "tags": ["rescue", "trust"]
}
```

### ItemDef

```json
{
  "id": "item.weapon.cold_iron_sword",
  "name": "寒铁剑",
  "type": "weapon",
  "commodity": "weapon",
  "base_value": 120,
  "tags": ["sword", "cold", "armor_break"],
  "equip_slot": "main_hand",
  "base_modifiers": {
    "attack": 8,
    "speed": -1
  }
}
```

### SkillDef

```json
{
  "id": "skill.palm.cold_tan_01",
  "name": "寒潭掌",
  "tags": ["palm", "cold", "control"],
  "cooldown": 2,
  "effects": [
    {"type": "damage", "scale": "inner", "power": 1.2},
    {"type": "apply_status", "status": "slow", "chance": 0.35, "duration": 2}
  ]
}
```

### MarketState

```json
{
  "id": "market.qinghe_town",
  "stock_index": {
    "food": 80,
    "herb": 45,
    "medicine": 35,
    "iron": 55,
    "contraband": 10
  },
  "demand_index": {
    "food": 60,
    "herb": 70,
    "medicine": 75,
    "iron": 40,
    "contraband": 30
  },
  "route_risk": 30,
  "law_heat": 20,
  "black_market_strength": 15
}
```

### CrimeRecord

```json
{
  "id": "crime.0001",
  "type": "theft",
  "severity": 35,
  "evidence_strength": 20,
  "witnesses": ["npc.qinghe.novice_guard_02"],
  "location": "tile.qinghe.white_crane_outer",
  "stolen_items": ["item.manual.white_crane_frag_01"],
  "known_to_factions": ["faction.white_crane"],
  "law_heat_delta": 15,
  "day": 35
}
```

### AgentProposal

```json
{
  "type": "rumor_draft",
  "related_event_id": "evt.000123",
  "location_id": "tile.qinghe.bamboo_road",
  "faction_id": "faction.six_doors",
  "text": "昨夜竹林道有锣声，像是六扇门在封路。",
  "expires_in_days": 5
}
```

---

## 4. Save 结构草案

```json
{
  "save_version": 1,
  "created_at": "2026-06-29",
  "world_seed": 123456,
  "current_day": 12,
  "player": {},
  "world": {},
  "markets": {},
  "factions": {},
  "npcs": {},
  "relationships": {},
  "crime_records": [],
  "inventory": [],
  "journal": {},
  "event_log": []
}
```

---

## 5. Content Linter 要检查

```text
ID 是否重复。
引用是否存在。
tag 是否注册。
loot table 权重是否 > 0。
price/base_value 是否合理。
NPC 是否成人才可 romance/marriage。
quest/clue 是否存在死链。
world tile 是否有有效 terrain。
local prefab 是否有出口。
AgentProposal schema 是否符合权限。
```

---

## 6. 数据存放建议

```text
res://data/
  items/
  skills/
  npcs/
  relationships/
  factions/
  economy/
  world_tiles/
  local_map_prefabs/
  quests/
  clues/
  crimes/
  rumors/
```

早期可以 JSON，后续可迁移为 Godot Resource。核心是：可 diff、可 lint、可测试。


---

<!-- Source: 12_VERTICAL_SLICE_QINGHE.md -->

# 第一可玩切片：《清河县行者篇》

版本：v0.1

---

## 1. 切片目标

证明核心乐趣：

```text
一个人来到清河县。
通过 world tile + local map 出行 farm。
刷资源、找线索、研究 build、挑战 boss。
结识 NPC，发展友情/恋爱可能。
可以行侠、旁观、偷学、劫掠。
邪道触发六扇门/锦衣卫压力。
经济和民生因玩家行为变化。
群架和围捕具有压迫感。
```

---

## 2. 大地图规模

```text
World Grid：20x20
核心可进入 tile：12 个左右
普通路过 tile：用于旅行、遭遇、经济和隐藏
```

核心地点：

```text
清河镇
茶摊
客栈
六扇门衙口
官道东段
竹林道
毒蛇谷
废弃镖局
破庙
白鹤观外山
黑风寨山脚
黑风寨内寨
渡口
隐藏剑冢边缘
```

---

## 3. 主要 NPC

### 陆青：小捕快 / 友情线

```text
身份：六扇门基层捕快。
价值观：守法、正直、同情百姓。
功能：案件线索、友情、官府视角、通缉冲突。
路线：知己 / 失望 / 亲自抓捕 / 私下放你一次。
```

### 林晚：药女 / 友情或恋爱/婚姻线

```text
身份：药王谷相关医者，暂居清河。
价值观：救人、诚实、反感残酷。
功能：治疗、采药、民生、毒术冲突、婚恋线。
路线：知己 / 恋人 / 伴侣 / 因邪道决裂 / 一起隐居。
```

### 沈鸦：山寨女子 / 黑道羁绊线

```text
身份：黑风寨边缘人物或二当家亲信。
价值观：现实、重义气、厌恶背叛。
功能：黑话、潜入、销赃、山寨内部线索、黑道/恋爱可能。
路线：同伙 / 恋人 / 被你拉出山寨 / 因背叛反目。
```

### 裴照雪：女捕头 / 高压关系线

```text
身份：六扇门或锦衣卫外围办案人。
价值观：秩序、责任、强硬。
功能：追捕、审问、官府高压、复杂关系。
路线：敬重 / 宿敌 / 合作 / 高难恋爱可能。
```

### 阿禾：茶摊姑娘 / 民间疾苦线

```text
身份：普通人，照顾病母，消息灵通。
价值观：活下去、感恩、恐惧江湖牵连。
功能：传闻、民生、普通生活、早期情感牵挂。
路线：被救 / 离城 / 被牵连 / 普通人婚恋线可能。
```

---

## 4. 主线钩子：失镖案与旧信

开局：

```text
玩家来到清河县，身上有一封残缺旧信。
旧信提到清河、白鹤观、某次失踪镖银或旧案。
同一时期，商会失镖、黑风寨扩张、六扇门查案。
```

玩家可通过多种路径推进：

```text
帮商会查案。
帮六扇门找证据。
与山寨接触。
夜探废弃镖局。
从茶摊传闻追查。
在白鹤观外山偷听。
冷眼旁观等各方冲突升级。
```

主线真相第一层：

```text
失镖不是单纯山贼劫掠。
镖银中夹带密信/禁物。
白鹤观、商会、官府都知道一部分。
玩家旧信与此有关。
```

---

## 5. Farm 地点

### 竹林道

```text
收益：轻功经验、蛇胆、伏击战、传闻。
隐藏：井底暗道、山寨货箱。
风险：夜间伏击、六扇门巡逻。
经济影响：商路风险。
```

### 毒蛇谷

```text
收益：药材、毒抗、毒术材料。
隐藏：蛊师洞口、林晚支线。
风险：中毒、迷路、毒雾。
经济影响：药材供应。
```

### 废弃镖局

```text
收益：破甲装备、旧账本、机关材料。
隐藏：地下货仓、旧案线索。
风险：机关、拾荒者、六扇门查案。
经济影响：商会信任、赃物来源。
```

### 白鹤观外山

```text
收益：心法线索、正派切磋、草药。
隐藏：送柴小道、藏经阁侧门。
风险：被认出、白鹤观追查、偷禁武。
经济影响：正派关系、禁品黑市。
```

### 黑风寨山脚

```text
收益：刀谱残页、山贼装备、黑市关系。
隐藏：后山潜入、粮仓、仓库钥匙。
风险：群战、报复、黑道牵连。
经济影响：匪患、商路、黑市货源。
```

---

## 6. Boss / 精英

### 黑风寨主

```text
机制：流血斩杀、召唤小弟、狂暴。
正面打法：抗流血、破甲、治疗。
build 打法：控制、毒掌、反击护体。
逃课：偷重刀、烧粮仓、收买二当家、后山偷宝不打。
后果：山寨残党、商会评价、黑市变化。
```

### 毒蛇谷蛊师

```text
机制：叠毒、召唤蛊虫、拖回合危险。
正面打法：抗毒、净化、爆发。
build 打法：远程/火攻/控制召唤。
逃课：提前烧蛊池、找林晚配药、偷解蛊铃。
后果：药材恢复、村镇疫病、林晚关系。
```

### 白鹤观守阁人

```text
机制：高防、反击、诵经护盾。
正面打法：破防、内伤、打断。
build 打法：毒伤绕防、控制打断。
逃课：夜潜绕过、易容、送柴道。
后果：偷学禁武、追查、关系冲突。
```

---

## 7. 邪道与执法切片

玩家可做：

```text
偷镖局货仓。
夜探白鹤观。
劫商队。
销赃。
杀证人。
伪造路引。
```

响应：

```text
轻罪：店家怀疑、价格变差、陆青盘问。
中罪：六扇门立案、告示、盘查、巡逻。
重罪：封城、围捕、朋友被问话。
越界：锦衣卫夜捕。
```

围捕战目标：

```text
逃离封锁，而不是杀光。
```

---

## 8. 经济切片

Market：

```text
清河镇市场
清河黑市
黑风寨黑市/赃物渠道
```

Commodity：

```text
food, herb, medicine, iron, weapon, information, contraband, manual
```

事件：

```text
CaravanProtected
CaravanRobbed
HerbsHarvested
ContrabandSold
CityLockedDown
BanditLeaderKilled
```

可见反馈：

```text
护镖后药价/粮价稳定。
劫镖后赃物短期获利，但黑市压价、商会敌对、六扇门 heat。
大量采药后药材资源下降，后续掉落变少。
封城后出入受限，黑市涨价，普通商店紧张。
```

---

## 9. 关系切片

每个重要 NPC 至少有：

```text
相识事件
一次共同经历
一次价值冲突
一次帮助/救援
一次可能分歧
```

林晚恋爱早期示例：

```text
相识：毒蛇谷采药遇险。
共同经历：救村中疫病。
冲突：玩家用毒逼供。
修复：玩家道歉/解释/隐瞒/继续。
暧昧：雨夜医庐照顾伤势。
分歧：玩家偷禁武或被通缉牵连她。
```

---

## 10. LLM 切片

第一版可用 mock 文本。接 LLM 后只做：

```text
茶馆传闻润色。
NPC 对玩家行为的反应文本。
通缉文书。
战报润色。
书信。
```

所有文本由结构化事件触发，不让 LLM 直接改状态。

---

## 11. 切片验收

这个切片好不好，看这几件事：

```text
玩家是否愿意为了某个目标重复进入竹林道/毒蛇谷/废镖局？
玩家是否能用不同 build 打同一个 boss？
偷学/偷货是否有诱惑，也有后续压力？
六扇门/锦衣卫是否让人想逃，而不是刷怪？
NPC 是否真的记住玩家行为？
经济变化是否能被玩家感知并理解？
world tile 与 local map 是否形成“出行感”？
```
