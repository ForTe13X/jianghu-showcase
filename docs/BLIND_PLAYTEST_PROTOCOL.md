# Xingzhe Jianghu — Independent Human Blind Playtest Protocol & Live Telemetry Intake Rubric (M101 / M108)

> **Report-70 Gap Closure Scope**  
> This protocol operationalizes Report-70 High Gap #1 (`DUAL_TRUTH_QA_CRITICS`): an executable, tamper-resistant **45-minute Independent Human Blind Playtest Protocol**, live client telemetry recorder (`client_telemetry_v1`), Chinese (`中文`) volunteer intake CLI ([`tools/record_human_playtest.py`](../tools/record_human_playtest.py)), and deterministic audit harness ([`tools/blind_playtest_harness.py`](../tools/blind_playtest_harness.py)) spanning all **31 Northern Song regions (`R1–R31`)** in the live Bevy client.
>
> **Zero-Greenwashing Mandate (Report-70 Law 1)**  
> This protocol and its companion CLIs make blind human playtesting **executable, auditable, and tamper-evident** — they **never** substitute for real external human volunteers. Raw `client_telemetry_v1` traces emitted by `jianghu_client --record-playtest <path>` ALWAYS stamp `participant_kind: "synthetic_harness_dryrun"` and **never** self-certify as `independent_human`. Promotion to `independent_human` happens **only** through `tools/record_human_playtest.py` after strict non-headless, duration (`>= 600s`), frame-count (`>= 1800`), bot/dev denylist, and explicit blind-attestation verification.
>
> *Scope note*: [`docs/playtest/HUMAN_GATE_KIT_V1.md`](playtest/HUMAN_GATE_KIT_V1.md) remains the 15-minute Qinghe slice kit for the legacy Godot prototype. This protocol governs the **full 31-region Bevy 3D client** launching with **Chinese (`中文`) in-game UI by default** (`等距实战 [F10]`, `建筑检视 [F10]`, `选项 [O]`, `舆图大观 [M]`, real-time *轻功* & combat, and *十二时辰* / *点茶* / *六扇门* economy loops).

---

## 1. Blinding Rules, Participant Eligibility & Facilitator Redlines

### 1.1 Participant Kinds (`participant_kind` — Strict 2-Value Enum)
| `participant_kind` | Meaning | Counts Toward Human Gate? | Required Attestation Flags |
|---|---|:---:|---|
| `independent_human` | External human volunteer playing live unassisted for the first time | **YES** (only if valid, `headless: false`, `duration_sec >= 600`, `frame_count >= 1800`) | `blind_unassisted: true`, `first_exposure: true` |
| `synthetic_harness_dryrun` | Deterministic harness dry-run, CI probe, or raw unpromoted `client_telemetry_v1` capture | **NEVER (`0`)** | `blind_unassisted: false`, `first_exposure: false` |

### 1.2 Independent Human Eligibility & Anti-Spoofing Rules
A session claiming `participant_kind: "independent_human"` (or attempting telemetry promotion via `tools/record_human_playtest.py`) is **automatically rejected** if ANY of the following holds:
1. **Missing or false attestation**: `blind_unassisted` is not strictly boolean `true`, OR `first_exposure` is not strictly boolean `true`.
2. **Headless or automated client telemetry**: `telemetry.headless` is `true` (only live windowed interactive runs can promote).
3. **Truncated runtime or frame floor**: `duration_sec < 600` (under 10 minutes) OR `frame_count < 1800` frames.
4. **Corrupted or forged `client_telemetry_v1`**: `frame_time_p50_us > frame_time_p95_us`, non-positive frame times, non-monotonic marker timestamps, out-of-range region ID (`<= 0` or `>= 32`), or forged raw `participant_kind != "synthetic_harness_dryrun"`.
5. **Bot / Agent / Developer Self-Test `tester_id`**: `tester_id` matches bot, LLM, AI agent, synthetic harness, CI runner, or developer/author/internal self-test patterns (e.g., `bot`, `agent`, `llm`, `ai`, `codex`, `claude`, `gemini`, `synthetic`, `dryrun`, `harness`, `dev`, `developer`, `author`, `owner`, `self`, `internal`, `coordinator`, `verifier`). Valid anonymized external IDs look like `ext_human_001`, `volunteer_p02`, or `blind_tester_03`.
6. **Self-facilitation**: Optional `facilitator_id` equals `tester_id` (case-insensitive).
7. **Assisted task recorded**: Any entry in `tasks_completed` has `"unassisted": false`.
8. **Synthetic session ID leakage**: `session_id` contains `synthetic`, `dryrun`, `bot`, `mock`, `fake`, or `spoof`.

### 1.3 Facilitator Redlines & Player-Facing Chinese Briefing Card (`中文`)
Before handing over keyboard and mouse:
1. Record `git rev-parse HEAD`, display resolution/FPS, and start an uncut screen recording.
2. Launch the Bevy client interactively on an isolated profile with live telemetry recording directed to `E:\tmp\jianghu` (**never** `C:` or `D:`):
   ```powershell
   jianghu_client --record-playtest E:\tmp\jianghu\raw_playtest_<id>.json
   ```
   (The client defaults to Chinese `UiLocale::Zh` UI; `[Shift+F12]` toggles live telemetry recording markers if needed, and `[F11]`/`选项 [O]` lets volunteers inspect `中文 -> 中/EN -> EN` switching.)
3. Hand the volunteer **only** the neutral Chinese briefing card below — **zero verbal hints** on keybindings, region names, boss patterns, build synergies, or UI locations:

> **志愿者盲测开场说明卡（唯一向盲测玩家宣读/展示的中文指引）：**  
> 「欢迎试玩《行者江湖》北宋开放世界武侠动作 RPG。本次试玩限时约 45 分钟，游戏默认以中文界面启动。请你**仅凭屏幕可见的画面与界面提示**自由探索（无需查阅文档、源码或控制台，也不要向主持人询问攻略与键位提示）。游玩过程中请尽量**边玩边口述**你的直觉判断——包括你对界面按钮、视角切换、大地图、招式对决与城镇营生的预期，以及任何让你犹豫、困惑或卡住的地方。如果遇到实在无法推进的卡点，请直接口述卡点并继续体验其他内容。」

If the facilitator answers a gameplay question or intervenes with input, the session is immediately marked **`blind_unassisted: false`** (contradicted) and **archived honestly** — never deleted or re-recorded to cherry-pick successes.

---

## 2. Structured 45-Minute Blind Playtest Rubric (6 Phases) & Chinese Volunteer Walkthrough

All timestamps (`timestamp_sec`) are integer seconds measured from **`t = 0`** when the volunteer takes control of the live client (`0 <= timestamp_sec <= duration_sec`, monotonically non-decreasing per telemetry stream).

| Phase # | Window (`mm:ss`) | Phase ID (`phase`) | Core Evaluation Focus (Dev Rubric) | Required Rubric Task IDs (`task_id`) |
|---:|:---:|---|---|---|
| **1** | `00:00–07:00` | `onboarding_iso_cutaway` | Default Chinese UI & orthographic cutaway readability (`等距实战 [F10]` -> `play_isometric`), HUD clarity, WASD movement, `[Space]` *轻功* jump, `[Shift]` dash, `[`/`]` 45° orbit, Mouse Wheel zoom, `选项 [O]` / `[F11]` locale check (`中文` -> `中/EN` -> `EN`), entering any Core Hub cutaway building (`16` walkable Qinghe interiors). | `task_iso_onboarding_walk`, `task_iso_cutaway_interior` |
| **2** | `07:00–13:00` | `archviz_dev_camera` | Toggling `[F10]` (or HUD pill `等距实战 [F10]` ↔ `建筑检视 [F10]`) into `archviz_dev`: verifying enclosed Song ceilings & Report-70 overlays, testing `[PageUp]`/`[PageDown]` eye elevation (`-0.8..32m`), `[ArrowUp]`/`[ArrowDown]` pitch (`-42°..+32°`), Mouse Wheel FOV (`28°..72°`), `[Home]` reset, optional `[F12]` inspection HUD, and clean `[F10]` return to `等距实战 [F10]`. | `task_f10_archviz_toggle`, `task_archviz_camera_controls` |
| **3** | `13:00–22:00` | `world_atlas_navigation` | Opening `舆图大观 [M]` (`world_map_atlas`): pan/zoom across the 23 Northern Song circuits (`2.82M km²`), testing category filters and coverage pills, fast-traveling to **`>= 2` Core regions (`R1–R13`)** and **`>= 2` Outer Macro regions (`R14–R31`)** (verifying `<= 3/3` GPU LRU streaming stability & landmark readability; `[N]` cycle fallback). | `task_atlas_core_travel`, `task_atlas_outer_travel` |
| **4** | `22:00–32:00` | `combat_boss_readability` | Cursor aim, LMB strike, RMB guard/parry, `[Shift]` dodge, `[Tab]` lock-on, 3-page Offering Deck cycling (`[Q]`/`[E]` pages, `[1]/[2]/[3]` or `[J]/[K]/[L]` slots), *门派* arts (`[4]–[9]`, `[F1]`, `[F2]`, `[-]`, `[=]`, `[0]`), `[F]` Rage Ultimate. Evaluate boss/citadel/tomb telegraph readability, hit feedback, and defeat causal clarity. | `task_combat_deck_cycle`, `task_boss_encounter_readability` |
| **5** | `32:00–40:00` | `culinary_bounty_economy` | Open Character Drawer `[C]` and inspect tabs via `[Tab]`; test `选项 [O]` drawer settings (`保存配置` / `恢复默认`), *点茶* / four-stage Song culinary loop `[B]`, *六扇门* bounty board & trade desk `[V]` / `[Ctrl+J]`, and *十二时辰* town-life readability on a disposable profile. | `task_culinary_loop`, `task_bounty_economy_loop` |
| **6** | `40:00–45:00` | `debrief_sus_triage` | Run `tools/record_human_playtest.py --interactive` in Chinese (`中文`) to collect blind attestations, 10-item Brooke SUS (`0–100`), friction triage, and 4 verbatim comprehension questions. | `task_debrief_sus_complete` |

### 2.1 Player-Facing Chinese Volunteer Walkthrough (志愿者分阶段体验观察清单 · 中文默认界面)

> Facilitator note: Only hand volunteers the neutral task goals below **without** explaining hidden shortcuts or mechanics. All UI labels match the live Chinese (`UiLocale::Zh`) default client.

1. **阶段一 · 初入江湖与等距实战（`00:00–07:00`）**  
   - 确认当前处于默认 **「等距实战 [F10]」** 视图，观察屏幕顶栏天气（如 `晴朗`）、视距与清河镇街景。  
   - 自由走动、跳跃施展轻功、旋转并缩放镜头，走进任意一处可进入的清河镇室内剖面建筑，口述屋顶切开后能否清晰分辨人物与家具位置。  
   - 可点击或按下 **「选项 [O]」** 检查画面与语言设置（若好奇可按 `[F11]` 观察 `中文 -> 中/EN -> EN` 切换后切回中文）。
2. **阶段二 · 建筑检视视角体验（`07:00–13:00`）**  
   - 按 `[F10]` 或点击顶栏按钮，从 **「等距实战 [F10]」** 切换至 **「建筑检视 [F10]」**。  
   - 自由调整高度、俯仰与镜头焦距，近距离观察宋式建筑屋檐与细部结构；完成后再次按 `[F10]` 返回 **「等距实战 [F10]」**，口述两种视角是否容易区分与找回默认视角。
3. **阶段三 · 舆图大观与大宋跨州游历（`13:00–22:00`）**  
   - 按 `[M]` 打开 **「舆图大观 [M]」**，缩放浏览北宋二十三路山川与标注筛选。  
   - 任选并前往至少 **2 处核心州镇**（如 `R1 清河镇`、`R6 汴京御街`、`R13 嵩山少林`）与 **2 处外域宏景**（如 `R14 临安西湖`、`R25 景德御窑`、`R31 自贡卓筒盐井`），口述切换过程是否流畅、地标是否一眼可辨。
4. **阶段四 · 招式对决与首领读招（`22:00–32:00`）**  
   - 在城外或城寨/地宫遭遇战中自由测试普攻、格挡、闪避、锁敌与技能翻页；若触发首领战或失利，请直接口述「是否看懂了敌人的危险招式与自己为何受击」。
5. **阶段五 · 市井营生、点茶与六扇门悬赏（`32:00–40:00`）**  
   - 体验角色面板 `[C]`、宋代点茶/食肆烹饪、六扇门悬赏与市集交易，并留意昼夜十二时辰变化与界面提示是否直观。
6. **阶段六 · 中文 SUS 问卷与四问复盘（`40:00–45:00`）**  
   - 结束试玩后，配合主持人运行 `tools/record_human_playtest.py --interactive`，如实完成中文 10 题 SUS 量表与以下 4 个复盘问题：
     1. *你理解本作的核心玩法目标是什么？*
     2. *「等距实战 [F10]」与「建筑检视 [F10]」的区别是否直观？*
     3. *打开「舆图大观 [M]」跨州域传送与查看大宋地理时，最顺手或最困惑的是什么？*
     4. *战斗读招、十二时辰/点茶/六扇门营生或「选项 [O]」中，哪一点最影响体验？*

**Facilitator check before handoff** — Use an isolated test profile. `[F9]` cycles the cinematic view. `[F6]` selects a slot and `[F5]` saves the character and raid record. Load only from the open drawer with its load button or `[Ctrl+L]`. The clock, position and random streams continue. Never test on a volunteer’s own saves. Outside the drawer `[G]` changes companion order and `[V]` at the tomb shrine resets that dungeon. Use the [live input contract](../rust/CONTRACT.md) for the remaining controls.

### 2.2 Mandatory View-Mode Coverage (`view_modes_tested`)
Every valid playtest session MUST exercise and record **all three** canonical view modes:
1. `play_isometric` — Default orthographic cutaway gameplay view (`等距实战 [F10]`; client telemetry tag `iso_play`).
2. `archviz_dev` — Free perspective architectural inspection view (`建筑检视 [F10]`; client telemetry tag `archviz_dev`).
3. `world_map_atlas` — Northern Song SRTM 23-circuit interactive Worldview Atlas (`舆图大观 [M]`; proven by `world_map_opened_count > 0` or `world_map_atlas` in `view_modes_used`).

Missing ANY of these three modes causes `--validate-session` (and human intake promotion) to **FAIL**.

---

## 3. Canonical 31 Northern Song Playable Regions (`region_id` `1..=31`)
## (大宋三十一域标准编号映射表)

Region IDs strictly span integer `1..=31` (matching `WorldRegionId` enum `0..=30` + 1 in `rust/crates/jianghu_world/src/settlement.rs`). Any ID `<= 0` or `>= 32` is rejected.

| ID | Tier (层级) | Rust Code | English Name | 中文名 | Circuit / Wave Anchor |
|---:|:---:|---|---|---|---|
| `1` | Core | `QingheTown` | Qinghe Town | 清河镇 | Jingdong East · Core Hub (16 cutaway buildings) |
| `2` | Core | `HerbValley` | Herb Valley | 西山药谷 | Core Hub · Bamboo Highland |
| `3` | Core | `SouthFishery` | South Fishery | 南岸渔港 | Core Hub · Canal Fishery |
| `4` | Core | `NorthernFrontier` | Northern Frontier | 北境关隘 | Core Hub · Frontier Pass |
| `5` | Core | `WudangPeak` | Mount Wudang | 武当山 | Jingxi South · Sacred Mountain |
| `6` | Core | `BianjingMetro` | Bianjing Capital | 汴京御街 | Kaifeng Capital · Imperial Boulevard |
| `7` | Core | `WindcliffCitadel` | Windcliff Citadel | 听风悬城 | Hedong · 4-Tier Vertical Citadel |
| `8` | Core | `QilianWilds` | Qilian Desert | 祁连大漠 | Qinfeng · Alpine Canyon & Oasis |
| `9` | Core | `SuzhouPeachTerrace` | Suzhou Terrace | 姑苏桃花坞 | Liangzhe · Jiangnan Canal Plaza |
| `10` | Core | `HuashanPrecipice` | Mount Hua | 西岳华山 | Yongxingjun · Knife-Edge Ridge |
| `11` | Core | `EmeiCloudSummit` | Mount Emei | 峨眉金顶 | Chengdu · Cloud Sea Summit |
| `12` | Core | `QuanzhouPort` | Quanzhou Port | 泉州刺桐港 | Fujian · Maritime Silk Road Port |
| `13` | Core | `SongshanShaolin` | Shaolin Temple | 嵩山少林 | Jingxi North · Pagoda Forest |
| `14` | Outer Macro | `LinanWestLake` | Lin'an West Lake | 临安西湖 | Liangzhe · Wave 1 |
| `15` | Outer Macro | `ChengduBrocade` | Chengdu Brocade | 成都锦官 | Chengdu · Wave 1 |
| `16` | Outer Macro | `DunhuangMogao` | Dunhuang Mogao | 河西敦煌 | Qinfeng · Wave 1 |
| `17` | Outer Macro | `LuoyangLongmen` | Luoyang Longmen | 洛阳龙门 | Jingxi North · Wave 2 |
| `18` | Outer Macro | `YangzhouCanal` | Yangzhou Canal | 扬州运河 | Huainan East · Wave 2 |
| `19` | Outer Macro | `YanyunPass` | Yanyun Pass | 燕云雄关 | Hebei · Wave 2 |
| `20` | Outer Macro | `GuangzhouFanfang` | Guangzhou Fanfang | 广州番坊 | Guangnan East · Wave 3 Capstone |
| `21` | Outer Macro | `TaishanAscent` | Mount Tai | 东岳泰山 | Jingdong East · Wave 3 Capstone |
| `22` | Outer Macro | `HengshanYuelu` | Yuelu Academy | 南岳岳麓 | Jinghu South · Wave 4 Frontier |
| `23` | Outer Macro | `JianmenPass` | Jianmen Pass | 剑门雄关 | Lizhou · Wave 4 Frontier |
| `24` | Outer Macro | `BaidiThreeGorges` | Baidi Three Gorges | 白帝夔门 | Kuizhou · Wave 4 Frontier |
| `25` | Outer Macro | `JingdezhenKiln` | Jingdezhen Kilns | 景德御窑 | Jiangnan East · Wave 5A City |
| `26` | Outer Macro | `WuchangYellowCrane` | Yellow Crane Tower | 武昌黄鹤楼 | Jinghu North · Wave 5A City |
| `27` | Outer Macro | `LushanWhiteDeer` | Lushan White Deer | 庐山白鹿洞 | Jiangnan West · Wave 5A City |
| `28` | Outer Macro | `BianheCanalLock` | Bianhe Canal Lock | 汴河运河大闸 | Jingdong West · Wave 5B Final |
| `29` | Outer Macro | `CangzhouSaltGranary` | Cangzhou Salt Granary | 沧州御河盐仓 | Hebei East · Wave 5B Final |
| `30` | Outer Macro | `LuzhouTeaPost` | Luzhou Tea Post | 庐州茶马驿城 | Huainan West · Wave 5B Final |
| `31` | Outer Macro | `ZigongSaltWell` | Zigong Salt Well | 自贡卓筒盐井 | Zizhou · Wave 5B Final |

---

## 4. Report-70 Friction & Defect Severity Taxonomy & Deterministic Scoring
## (第70号报告体验摩擦与缺陷分级体系及确定性评分公式)

### 4.1 Severity Taxonomy (`friction_events[].severity`)
| Code | Label (EN / ZH) | Definition (判定标准) | Penalty Weight | Release Impact (放行影响) |
|:---:|---|---|---:|---|
| **`P0`** | **P0 Blocker** (`严重阻断`) | Crash, freeze, soft-lock, geometry fall-through / permanent trap, broken `[M]` fast-travel leaving player stranded, or complete inability to progress without facilitator intervention. | `-25` pts | **Immediate Release Block** (`0` tolerance) |
| **`P1`** | **P1 Major** (`主要障碍`) | Severe confusion (`> 30s` stall or failed task), illegible boss telegraph causing unfair death, HUD occlusion blocking clicks, `[F10]` camera disorientation without clear recovery, unreadable localization/mojibake on core controls, or broken culinary/bounty feedback loop. | `-10` pts | **Release Hold if repeated across `>= 2` independent testers** |
| **`P2`** | **P2 Friction** (`体验摩擦`) | Minor hesitation (`10–30s`), discoverability lag on secondary keybinds (`PageUp/PageDown`, `[Q]/[E]` deck pages), tooltip wording ambiguity, or visual polish friction where the tester self-recovers unassisted. | `-3` pts | **Tracked Polish Backlog** |

Allowed `friction_events[].category` values (snake_case):
`onboarding_hud`, `iso_cutaway`, `archviz_toggle`, `camera_controls`, `world_atlas`, `region_streaming`, `combat_deck`, `boss_readability`, `culinary_loop`, `bounty_economy`, `localization`, `performance_stability`.

### 4.2 Deterministic Ergonomics & Tail-Risk Scoring Formulas (纯确定性评分算法)
To uphold Report-70 Law 1 (Tail-Risk Focus & Zero Greenwashing), `tools/blind_playtest_harness.py` evaluates every validated session deterministically using pure integer/fixed-point arithmetic where possible:
1. **Brooke SUS Score (`sus_score_0_100`)**: If the 10-item `sus_answers_1_5` array is recorded, exact parity is verified:
   $$\text{SUS} = 2.5 \times \left(\sum_{i \in \{1,3,5,7,9\}} (a_i - 1) + \sum_{i \in \{2,4,6,8,10\}} (5 - a_i)\right) \in [0, 100]$$
2. **Friction Penalty**:
   $$\text{friction\_penalty} = \min(100,\; 25 \cdot N_{P0} + 10 \cdot N_{P1} + 3 \cdot N_{P2})$$
3. **Per-Session Ergonomics Composite (`ergonomics_score_0_100`)**:
   - `task_completion_pct = 100.0 * completed_tasks / total_tasks`
   - `region_breadth_pct = min(100.0, 25.0 * unique_core_regions + 25.0 * unique_outer_regions)` (reaches `100.0%` at `>= 2` Core + `>= 2` Outer regions, or `>= 4` combined across both tiers when both tiers are represented; capped at `50.0%` if either Core or Outer tier is missing!)
   - `raw_ergonomics = 0.50 * sus_score_0_100 + 0.30 * task_completion_pct + 0.20 * region_breadth_pct`
   - `ergonomics_score_0_100 = clamp(round(raw_ergonomics - friction_penalty, 2), 0.0, 100.0)`
4. **Human Cohort Release Gate Criteria (真人队列放行门槛 — `independent_human` ONLY)**:
   - Minimum **`>= 3`** verified `independent_human` sessions (`synthetic_harness_dryrun` NEVER counts!).
   - **`0`** total `P0 Blocker` events across the human cohort.
   - **`0`** repeated `P1 Major` hotspot `(category, region_id)` hit by **`>= 2`** distinct human testers.
   - Worst-session (Report-70 Tail-Risk) `sus_score_0_100 >= 68.0` and cohort mean `ergonomics_score_0_100 >= 75.0`.
   - Collective human cohort covers both Core (`R1–R13`) and Outer Macro (`R14–R31`) tiers.

---

## 5. Exact Telemetry Session JSON Schema (`schema_version: 1`)
## (盲测遥测会话精确 JSON 结构规范)

Archive real external volunteer sessions as individual JSON files under `reports/playtests/<session_id>.json`. Synthetic harness dry-runs must be written **only** to scratch (`E:\tmp\jianghu\m101_synthetic_playtest.json`) and never mixed into human session counts.

### 5.1 Required Top-Level Fields
| Field | Type | Constraints (校验规则) |
|---|---|---|
| `schema_version` | `int` | Strictly `1`. |
| `session_id` | `str` | Regex `^[A-Za-z0-9][A-Za-z0-9._-]{2,63}$`. For `independent_human`, must not contain synthetic/bot/dryrun/mock/fake tokens. |
| `participant_kind` | `str` | Strictly `"independent_human"` or `"synthetic_harness_dryrun"`. |
| `tester_id` | `str` | Non-empty identifier (`3..64` chars). For `independent_human`, strictly screened against bot/agent/dev-self patterns. |
| `blind_unassisted` | `bool` | Strictly `true` for `independent_human`; strictly `false` for `synthetic_harness_dryrun`. |
| `first_exposure` | `bool` | Strictly `true` for `independent_human`; strictly `false` for `synthetic_harness_dryrun`. |
| `build_commit` | `str` | Git hex hash (`7..40` hex chars, e.g. `abcefc96`). |
| `duration_sec` | `int` | `1 <= duration_sec <= 14400`; MUST be `>= 600` for `independent_human`. |
| `regions_visited` | `list[object]` | Non-empty list of `{ "region_id": int(1..=31), "timestamp_sec": int(0..=duration_sec), "dwell_sec": int(>=0) }`; `timestamp_sec` must be monotonically non-decreasing. |
| `view_modes_tested` | `list[str]` | Distinct list strictly from `{"play_isometric", "archviz_dev", "world_map_atlas"}`; MUST contain **all 3** required modes. |
| `tasks_completed` | `list[object]` | Non-empty list of `{ "task_id": str, "phase": str, "timestamp_sec": int(0..=duration_sec), "completed": bool, "unassisted": bool }`; `timestamp_sec` must be monotonically non-decreasing; `unassisted` must be `true` for all tasks in `independent_human` sessions. |
| `friction_events` | `list[object]` | List (possibly empty) of `{ "event_id": str, "timestamp_sec": int(0..=duration_sec), "region_id": int(1..=31), "view_mode": str, "severity": "P0"|"P1"|"P2", "category": str, "summary": str, "recovered_unassisted": bool }`; `timestamp_sec` must be monotonically non-decreasing. |
| `sus_score_0_100` | `float \| int` | Finite numeric value in `[0.0, 100.0]` (not boolean). Optional `sus_answers_1_5` (10 ints in `1..=5`), if provided, must exactly match the Brooke SUS formula. |
| `notes` | `str` | Debrief & verbatim 4-question transcript notes (non-empty string required for `independent_human`). |

Optional top-level metadata fields: `facilitator_id` (`str`, must differ from `tester_id` for `independent_human`), `recording_sha256` (`str`, 64-char hex or `"synthetic_no_video_recording"`), `sus_answers_1_5` (`list[int]`, length 10).

### 5.2 Minimal Valid Example (`independent_human` Template)
```json
{
  "schema_version": 1,
  "session_id": "playtest_2026_12_20_volunteer_001",
  "participant_kind": "independent_human",
  "tester_id": "ext_volunteer_001",
  "facilitator_id": "facilitator_01",
  "blind_unassisted": true,
  "first_exposure": true,
  "build_commit": "abcefc96",
  "duration_sec": 2700,
  "regions_visited": [
    { "region_id": 1, "timestamp_sec": 0, "dwell_sec": 780 },
    { "region_id": 6, "timestamp_sec": 810, "dwell_sec": 300 },
    { "region_id": 14, "timestamp_sec": 1140, "dwell_sec": 240 },
    { "region_id": 25, "timestamp_sec": 1410, "dwell_sec": 270 }
  ],
  "view_modes_tested": [
    "play_isometric",
    "archviz_dev",
    "world_map_atlas"
  ],
  "tasks_completed": [
    { "task_id": "task_iso_onboarding_walk", "phase": "onboarding_iso_cutaway", "timestamp_sec": 180, "completed": true, "unassisted": true },
    { "task_id": "task_iso_cutaway_interior", "phase": "onboarding_iso_cutaway", "timestamp_sec": 390, "completed": true, "unassisted": true },
    { "task_id": "task_f10_archviz_toggle", "phase": "archviz_dev_camera", "timestamp_sec": 510, "completed": true, "unassisted": true },
    { "task_id": "task_archviz_camera_controls", "phase": "archviz_dev_camera", "timestamp_sec": 720, "completed": true, "unassisted": true },
    { "task_id": "task_atlas_core_travel", "phase": "world_atlas_navigation", "timestamp_sec": 900, "completed": true, "unassisted": true },
    { "task_id": "task_atlas_outer_travel", "phase": "world_atlas_navigation", "timestamp_sec": 1260, "completed": true, "unassisted": true },
    { "task_id": "task_combat_deck_cycle", "phase": "combat_boss_readability", "timestamp_sec": 1680, "completed": true, "unassisted": true },
    { "task_id": "task_boss_encounter_readability", "phase": "combat_boss_readability", "timestamp_sec": 1920, "completed": true, "unassisted": true },
    { "task_id": "task_culinary_loop", "phase": "culinary_bounty_economy", "timestamp_sec": 2190, "completed": true, "unassisted": true },
    { "task_id": "task_bounty_economy_loop", "phase": "culinary_bounty_economy", "timestamp_sec": 2400, "completed": true, "unassisted": true },
    { "task_id": "task_debrief_sus_complete", "phase": "debrief_sus_triage", "timestamp_sec": 2680, "completed": true, "unassisted": true }
  ],
  "friction_events": [
    {
      "event_id": "fr_001",
      "timestamp_sec": 620,
      "region_id": 1,
      "view_mode": "archviz_dev",
      "severity": "P2",
      "category": "camera_controls",
      "summary": "Tester took 15s to discover PageUp/PageDown elevation adjustment in ArchViz mode before self-recovering.",
      "recovered_unassisted": true
    }
  ],
  "sus_answers_1_5": [4, 2, 4, 2, 4, 2, 4, 2, 4, 2],
  "sus_score_0_100": 75.0,
  "notes": "Blind volunteer completed core + outer regions unassisted; clear ISO cutaway and [M] atlas; minor PageUp/PageDown discovery lag."
}
```

---

## 6. Live Client Telemetry (`client_telemetry_v1`) & Human Intake Pipeline (`record_human_playtest.py`)

### 6.1 Raw `client_telemetry_v1` JSON Contract (`jianghu_client --record-playtest <path>`)
The Bevy client (`playtest_recorder.rs`) writes raw session metrics strictly to an `E:`-drive path (never `C:` or `D:`) using the locked `client_telemetry_v1` schema below. The client **never** self-certifies as `independent_human`.

| Field | Type | Constraints |
|---|---|---|
| `schema_version` | `int` | Strictly `1`. |
| `format` | `str` | Strictly `"client_telemetry_v1"`. |
| `participant_kind` | `str` | Strictly `"synthetic_harness_dryrun"` (any other value in raw telemetry is rejected as forged). |
| `headless` | `bool` | `true` for headless/automated runs; `false` for live windowed sessions (`true` blocks human promotion). |
| `build_commit` | `str` | `7..40` hex git commit hash (fallback `"000000000000"`). |
| `duration_sec` | `int` | Positive monotonic runtime (`1..=14400`; `>= 600` required for `independent_human` promotion). |
| `frame_count` | `int` | Positive frame count (`>= 1`; `>= 1800` required for `independent_human` promotion). |
| `frame_time_p50_us` | `int` | Positive median frame time in microseconds (`> 0`). |
| `frame_time_p95_us` | `int` | Positive 95th-percentile frame time in microseconds (`> 0`, strictly `frame_time_p50_us <= frame_time_p95_us`). |
| `default_locale` | `str` | One of `"zh"`, `"bilingual"`, `"en"` (client default `"zh"`). |
| `regions_visited` | `list[int]` | Non-empty array of canonical Northern Song region IDs `1..=31`. |
| `view_modes_used` | `list[str]` | Non-empty distinct list from `{"iso_play", "archviz_dev", "world_map_atlas"}` (`iso_play` maps to `play_isometric`; `world_map_opened_count > 0` proves `world_map_atlas`). |
| `options_opened_count` | `int` | Non-negative count of `选项 [O]` drawer opens. |
| `world_map_opened_count` | `int` | Non-negative count of `舆图大观 [M]` atlas opens. |
| `combat_encounters` | `int` | Non-negative count of combat encounters entered. |
| `friction_markers` | `list[object]` | Array (may be empty) of `{ "timestamp_sec": int(0..=duration_sec), "reason": str, optional "region_id": int(1..=31), optional "view_mode": str }` with monotonically non-decreasing `timestamp_sec`. |

### 6.2 End-to-End Live Human Intake & Audit Commands

```powershell
# 1. Capture live interactive client telemetry on E:\ (never C: or D:):
jianghu_client --record-playtest E:\tmp\jianghu\raw_playtest_vol001.json

# 2. Validate raw client_telemetry_v1 invariants & check human promotion eligibility:
python tools/blind_playtest_harness.py --ingest-telemetry E:\tmp\jianghu\raw_playtest_vol001.json --require-human-eligible

# 3A. Run interactive Chinese (中文) volunteer questionnaire & promote validated session:
python tools/record_human_playtest.py --interactive --telemetry E:\tmp\jianghu\raw_playtest_vol001.json --out reports/playtests/playtest_vol001.json

# 3B. Or merge scripted/transcribed SUS + friction answers JSON non-interactively:
python tools/record_human_playtest.py --from-client-telemetry E:\tmp\jianghu\raw_playtest_vol001.json --answers-json E:\tmp\jianghu\answers_vol001.json --out reports/playtests/playtest_vol001.json

# 4. Validate a single archived blind-playtest session JSON:
python tools/blind_playtest_harness.py --validate-session reports/playtests/playtest_vol001.json

# 5. Run deterministic synthetic dry-run (writes E:\tmp\jianghu\m101_synthetic_playtest.json,
#    verifies independent_human_sessions == 0 and synthetic_dryruns_verified == 1):
python tools/blind_playtest_harness.py --dry-run-synthetic

# 6. Run full audit (scans reports/playtests/, runs synthetic + telemetry intake negative controls,
#    writes reports/bevy_showcase/M101_BLIND_PLAYTEST_HARNESS_AUDIT.md):
python tools/blind_playtest_harness.py --audit

# 7. Run unit & anti-tautology negative-control test suite:
python -m unittest tools.tests.test_m101_blind_playtest -v
```
