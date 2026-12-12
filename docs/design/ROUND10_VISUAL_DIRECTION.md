# Round 10 视觉方向：先建立层级，不把方向稿当成界面实现

> 状态：**visual spike 3/3 accepted，未接入产品**  
> 资产状态：**3/3 张最终 640×360 PNG**。2026-08-05 内置 `image_gen` 恢复后完成菜单、七格地图与战败观察三稿；两次旧超时和一张地图 reject 源稿均保留在生成账，不冒充成功。没有使用 CLI/API fallback。  
> 目标：为菜单、七格世界地图、自动战斗结果/败因建立一个可比较、可否决的共同视觉语言。方向稿不证明玩家侧完成，也不冻结最终文案。

## 1. 输入与问题判断

以下三张图只作为问题与布局参考，不是编辑目标，也不是生成资产来源：

| 参考图 | 观察到的问题 | 必须保留的产品事实 |
|---|---|---|
| `reports/shots/x3_world_fresh_no_medicine.png` | 状态、路线、强敌、武学、行囊和参悟落在同一文字平面；主要行动依赖整页滚动后才能定位 | 当前地点、路线成本、敌我差值、装备/武学状态仍须可查 |
| `reports/shots/q4_world_boss_weakness.png` | boss 弱点存在，但和路线、挑战按钮、武学列表争夺同一层级；“为什么现在不能打”不够像一个决策 | boss 弱点和参悟要求必须保持为规则事实，而不是视觉暗示 |
| `reports/shots/w1_duel_rival_breakdown.png` | 胜负埋在逐回合日志内；左右实体和大块空白没有承担结果层级；败因需要玩家自己反推 | 日志必须保留可展开入口；败因只能来自确定性战斗事实 |

因此，这一轮视觉 spike 只验证一个结构：

1. 首屏先回答“我在哪／发生了什么”；
2. 再给一个最主要的可执行选择；
3. 细节、日志和解释退到稳定的次级区域；
4. 色彩只编码状态和焦点，不替代文字或规则。

## 2. 共同视觉系统

### 2.1 Grid 与几何

- 目标画布：`640 × 360`，16:9；所有最终 spike PNG 必须精确满足该尺寸。
- 基础栅格：`8 px`；主要外边距 `16 px`，区块间距 `8 px`，紧邻元素 `4 px`。
- 面板：直角矩形、`1 px` 边线；不使用卷轴边框、龙纹框、发光描边或拟物纸张。
- 交互状态：默认、hover/focus、selected、disabled 四态必须同时依靠明度/边线/标记区分，不能只靠红绿色相。
- 字体意图：Fusion Pixel 风格的 CJK 像素字宽与节奏，但不复制或捆绑任何特定字体文件；正式集成前单独完成字体许可审查。

### 2.2 Restrained wuxia palette

| Token | Hex | 用途 |
|---|---:|---|
| `ink` | `#171A1B` | 页面底色、最深层 |
| `charcoal` | `#252B2B` | 面板与次级区域 |
| `paper` | `#E7DFC8` | 主文字、关键读数 |
| `pine` | `#344D45` | 静态地形、非焦点轮廓 |
| `jade` | `#5F786A` | 可行路线、确认、玩家状态 |
| `lacquer` | `#A4443E` | 危险、失败、不可逆提醒；不得大面积铺底 |
| `gold` | `#B89B5E` | selected、完成态、罕见奖励 |

允许用上述颜色的像素抖动形成层次；禁止新增霓虹色、连续渐变、半透明玻璃和高光材质。

### 2.3 文案约束

- 生成稿只用短 ASCII 占位标签，避免把生成器不可靠的中文渲染当成最终文案。
- 方向稿里的文字只说明信息密度和优先级，不得直接截图切片进正式 UI。
- 正式中文必须来自项目注册表/本地化资源，并由真实 UI 控件渲染。

## 3. 三张方向稿规格与最终 prompt

### A. 主菜单 — `r10_menu_direction.png`

**适用：** 首屏密度、主行动和次行动的权重、克制的武侠氛围、负空间。  
**不适用：** 最终标题字形、背景美术成品、按钮文案、可直接切片的 UI 组件。

最终 prompt：

```text
Use case: ui-mockup
Asset type: 16:9 desktop game UI visual direction mockup, target canvas exactly 640x360
Primary request: A restrained wuxia pixel-art main menu for a deterministic text-forward RPG called JIANGHU, solving a current dense gray text harness by creating clear hierarchy. Production UI direction board, not concept art.
Scene/backdrop: dark ink-charcoal night landscape reduced to blocky silhouettes: mountain ridge, tiny distant pavilion, reed bank, pale mist. No character portrait.
Subject: small title, one strongly selected primary action, three quiet secondary actions, compact build marker.
Style/medium: crisp low-resolution pixel-art game UI; Fusion-Pixel-style CJK typography intent without copying a specific font; disciplined 8-pixel grid; rectangular panels; one-pixel borders; no glossy rendering.
Composition/framing: exact 16:9 frame. Left 38 percent is a compact vertical menu; right 62 percent is atmospheric negative space. Selected action immediately obvious.
Color palette: only ink #171A1B, charcoal #252B2B, warm paper #E7DFC8, pine #344D45, weathered jade #5F786A, lacquer red #A4443E, aged gold #B89B5E, or close pixel-dithered mixtures.
Text (verbatim): "JIANGHU", "NEW ROAD", "CONTINUE", "JOURNAL", "EXIT", "R10"
Constraints: only these short labels; no Chinese copy; practical readable UI; strong focus; pixel-perfect hard edges; no logos; no trademarked symbols; no watermark; no ornate frame; no dense decoration; no photorealism; no gradients; no tiny body text.
```

### B. 七格世界地图 — `r10_world_map_direction.png`

**适用：** 七地点拓扑、当前位置、可走/不可走、路线成本与强敌提示的层级。  
**不适用：** 新增自由移动、程序地图、地图几何所暗示的实际距离，或改变既有路线规则。

最终 prompt：

```text
Use case: ui-mockup
Asset type: 16:9 desktop game UI visual direction mockup, target canvas exactly 640x360
Primary request: A restrained wuxia pixel-art world atlas screen for a deterministic text-forward RPG. Show exactly seven connected location cells and make the next travel choice legible without a long scrolling text page. Production UI direction board, not concept art.
Scene/backdrop: flat ink-charcoal interface surface with a minimal topographic suggestion made only from pixel clusters; no painted panorama.
Subject: exactly seven distinct map nodes connected by route lines; one gold current-location marker; two jade reachable routes; blocked routes subdued; one lacquer boss warning. A compact selection panel shows route time, risk, known clue, and one primary travel action.
Style/medium: crisp low-resolution pixel-art game UI; Fusion-Pixel-style CJK typography intent without copying a specific font; disciplined 8-pixel grid; rectangular panels; one-pixel borders.
Composition/framing: exact 16:9 frame. Thin status strip at top, map occupies left-center 68 percent, selected-location panel occupies right 32 percent, one action strip at bottom. No scrolling list.
Color palette: only ink #171A1B, charcoal #252B2B, warm paper #E7DFC8, pine #344D45, weathered jade #5F786A, lacquer red #A4443E, aged gold #B89B5E, or close pixel-dithered mixtures.
Text (verbatim): "DAY 04", "HP 84", "ATLAS", "YOU", "2 DAYS", "RISK", "CLUE", "TRAVEL"
Constraints: exactly seven location nodes, no more and no fewer; only these short labels; no Chinese copy; practical readable UI; selected, reachable, blocked, and boss states must be visually distinct; no logos; no trademarked symbols; no watermark; no ornate frame; no photorealism; no gradients; no tiny body text.
```

### C. 自动战斗结果／本场观察 — `r10_battle_result_direction.png`

**适用：** 结果第一、结构化观察第二、完整日志第三的阅读次序。  
**不适用：** 从观察反推战斗公式/因果/反事实，凭空给 build、装备、路线或行动建议，用颜色取代确定性 evidence，或隐藏完整日志。

最终 prompt：

```text
Use case: ui-mockup
Asset type: 16:9 desktop game UI visual direction mockup, target canvas exactly 640x360
Primary request: A restrained wuxia pixel-art automatic battle result screen for a deterministic text-forward RPG. Make the defeat unmistakable, then present exactly three observed facts from the finished battle before the detailed combat log. This is an evidence-only observation screen, never a causal diagnosis and never a recommendation. Production UI direction board, not concept art.
Scene/backdrop: flat ink-charcoal interface surface; two tiny abstract combatant silhouettes only as anchors, not character art.
Subject: one unmistakable lacquer defeat banner; compact final HP comparison; exactly three ranked observation cards with small evidence marks; a collapsed secondary timeline panel labeled LOG; one neutral RETURN control. No recommended action.
Style/medium: crisp low-resolution pixel-art game UI; Fusion-Pixel-style CJK typography intent without copying a specific font; disciplined 8-pixel grid; rectangular panels; one-pixel borders.
Composition/framing: exact 16:9 frame. Result and HP occupy top 25 percent; three observation cards form the central reading path; collapsed LOG and RETURN sit at bottom.
Color palette: only ink #171A1B, charcoal #252B2B, warm paper #E7DFC8, pine #344D45, weathered jade #5F786A, lacquer red #A4443E, aged gold #B89B5E, or close pixel-dithered mixtures.
Text (verbatim): "DEFEAT", "YOU 0", "RIVAL 19", "OBSERVED", "1 BLOCKED", "2 SHIELD", "3 MISS", "LOG", "RETURN"
Constraints: exactly three observation cards; only these short labels; no Chinese copy; do not use WHY, CAUSE, BECAUSE, TRY, BUILD, RECOMMEND, TIP, or NEXT; do not suggest an action; evidence marks must visually belong to their observation cards; no invented reward; no logos; no trademarked symbols; no watermark; no ornate frame; no photorealism; no gradients; no tiny body text.
```

## 4. 来源与许可记录

计划中的三张最终 PNG 均必须满足：

- 来源标记：`AI-generated with OpenAI built-in image_gen`；
- 外部资产：`none`；
- 输入参考：仅人工观察上述三张项目截图的问题，不进行像素复制、拼贴或编辑；
- 字体：图内生成文字只是占位像素，不是可分发字体文件；
- 产物位置：验收稿放在 `reports/mockups/r10/`；若后续确需供 Godot 内调研，再复制到 `godot/assets/visual_spike/`，两处均不得被正式 scene 引用；
- 当前事实：三张最终稿均由 OpenAI built-in `image_gen` 生成源图，中心裁为 16:9 后用 nearest-neighbor 归一化到 640×360；外部资产为 none。生成源、reject 源、最终哈希与人工检查见 `reports/mockups/r10/GENERATION_STATUS.md`。

## 5. Integrator kill gate

只有一张方向稿同时通过以下检查时，integrator 才能提取布局原则；否则整张否决，不做“先接进去再说”：

1. 文件是 `640 × 360` PNG，人工 `view_image` 检查无裁切、无水印、无伪中文和明显乱码；
2. 色彩、8px 栅格、焦点层级与本文件一致，缩到 50% 仍能找出唯一主要行动；
3. 地图稿恰好七格；战斗稿恰好三条观察事实且没有因果/推荐标签；标签没有暗示不存在的规则或功能；
4. selected/reachable/blocked/danger 在去色后仍可区分；
5. 方向稿只作为对照，不进入正式运行时资源，不用于证明“玩家侧完成”；
6. 正式实现必须使用 Godot 控件、真实规则数据和已许可字体重新搭建；不得把整张图或其文字切片为 UI；
7. integrator 提交必须带实际界面截图、窄测、full gate 结果和对照说明；任一失败则回退实现，不修改 contract/rules 来迁就方向稿。

## 6. 恢复生成后的验收步骤

1. 逐张调用内置 `image_gen`，每个 prompt 单独生成，不做 `n` 批量变体；
2. 把返回的选定源图复制进 `reports/mockups/r10/`，保留描述性文件名；
3. 若源图不是 16:9，优先重新生成；仅在构图完整时使用中心裁切，再用 nearest-neighbor 缩放为 `640 × 360`；
4. 用图像元数据检查尺寸，再用 `view_image(detail=original)` 人工检查三张图；
5. 在 `reports/mockups/r10/GENERATION_STATUS.md` 逐项记录原始生成路径、最终路径、尺寸、检查结果和 reject 理由；
6. 只有 3/3 均通过才将 R10-04 标为完成。2026-08-05 已满足；这只完成方向稿，不升级任何产品、真人理解或可玩性 claim。
