# Xingzhe Jianghu — Unified Project Progress, Governance & Options Dashboard (`全仓统一进度、治理与选项总览`)

> **Auto-Generated Single-Source-of-Truth Dashboard (机器直采统一总览 — 零硬编码百分比)**  
> Generated deterministically by `tools/unified_progress_dashboard.py` directly from live JSON SSOT, monotonic critic ratchet reports, anti-drift gates, Godot/Lore governance measurements, git commit history, and read-only sibling research reports.

## 1. Executive Governance & Progress Verdict (综合治理与进度结论)

- **Repo-Wide Overall Verdict (全仓综合状态)**: **`PASS`** — PASS — All 5/5 core governance gates and all live docs green (`通过 — 全仓 5/5 核心治理门禁与活文档零漂移`)
- **Core Governance Gates Verdict (核心门禁结论)**: **`PASS`** (`5/5` core gates green)
- **Bevy 3D Honest Full-Game Completion (缺口折算综合完成度)**: **`89.4%`** (`8935 bps`) | **Unclosed Gap (待闭环缺口)**: **`10.7%`** (`1065 bps`)
- **Breadth vs. Depth Anti-Greenwashing Guard (表层广度 vs 深度实装防虚高)**: Breadth `98.1%` vs. Depth `87.7%` | Worst-3 Tail `85.0%` | Proxy Inflation Guard `+8.8%` | Open Gaps: **`0` Critical · `0` High · `7` Moderate · `1` Low**
- **Deterministic Provenance (确定性溯源锚点)**: Milestone `M112` · Snapshot `StateHash` `52bf21ab222f8b9b` · Formula `0.40*DepthMean + 0.35*Worst3Depth + 0.25*BreadthMean` · Dashboard Digest `e9b4d2a52dde7f32`
- **World Atlas Coverage (九州版图与可玩域)**: `23/23` circuits (`100.0%` geo), `31/31` playable regions, AR7 `86/86`, `19` quest pins

| Governance Surface (治理平面) | Live Gate / Source (实测来源) | Status (状态) | Measured Evidence (实测证据) |
|---|---|:---:|---|
| **SSOT Progress Anti-Drift** (进度防漂移) | `tools/check_progress_sync.py` | **`PASS`** | `4` checks passed, `0` drift violation(s); hash `52bf21ab222f8b9b` |
| **Monotonic Critic Ratchet** (单调棘轮质检) | `tools/check_critic_ratchet.py` + `tools/critic_policy.json` | **`PASS`** | **`21/21`** locked axes passed (`0` parse error(s), `0` downgrade error(s)) |
| **Godot Lab STATUS Freshness** (Lab交接新鲜度) | `tools/check_status_freshness.py` | **`PASS`** | `6` lab(s), threshold `2`, `0` stale |
| **Godot vs. Bevy Gate Reconciliation** (双轨门禁分界) | `tools/check_docs.py` (gates & roster) | **`PASS`** | Godot `9` gates (`7` Py + `--import` + GUT) + Bevy/Unified `2` Py gates; `0` gate finding(s), `0` roster gap(s) |
| **Live-Doc Number Scan (Full)** (活文档全量数字扫描) | `tools/check_docs.py` (`6` docs) | **`PASS`** | `0` total finding(s) (`0` in non-README docs, `0` pre-existing in `README.md`) |

## 2. Bevy 3D Eight-Pillar Progress Ledger (`M112` SSOT — 八大支柱诚实进度)

| Pillar Code (支柱) | Title (EN / 中文) | Breadth | Depth | Effective | Depth Gap | Overstate | Severity | Report-70 Ref | Open Sub-Gaps (待闭环子缺口) |
|---|---|---:|---:|---:|---:|---:|:---:|---|---|
| `WORLD_ATLAS_BREADTH` | World Geography, 23 Circuits & Cutaway Interiors (大宋二十三路版图与建筑室内剖面) | `100.0%` | **`85.5%`** | **`89.1%`** | `-14.5%` | `+10.9%` | **MODERATE** | Struggle 1 · Absorption Gap (M102/M111/M112 Interiors, Minimap & Hysteresis) | Bespoke hand-authored exterior/interior architectural landmark variety across all 18 outer macro cities (R14-R31) remains open |
| `CHARGEN_BIOMECH_V2` | Character Diversity, Rig Fidelity & Biomechanics (角色多样性、骨骼精度与仿生步态) | `98.0%` | **`88.5%`** | **`90.9%`** | `-11.5%` | `+7.1%` | **MODERATE** | Report 70 §3.1 & Report 75 · M98/M103/M106/M112 CharGen, VAT & LOD Hysteresis | Artist-sculpted skin pore/normal maps & full live swap of all 132 HM08 crowd instances onto bespoke 72-joint rigs remain open |
| `ZEROCLIP_PHYSICS_SDF` | Exact Zero-Clip Geometry & Whole-Scene Physics (精确零穿模与全场景刚柔物理) | `95.5%` | **`86.5%`** | **`88.8%`** | `-13.5%` | `+6.8%` | **MODERATE** | Struggle 2-3 · Law 4 (M99/M109/M112 Live 60Hz Crowd & Integer Determinism) | GPU skin-matrix readback for full 100k Tier-2 distant actors & live physics settling across all 18 outer-region interiors remain open |
| `ASSET_PBR_FIDELITY` | 3D Asset Sculpting, PBR Surfaces & Botaniq Flora (3D资产精雕、PBR材质与植被生态) | `99.0%` | **`89.5%`** | **`91.9%`** | `-10.5%` | `+7.1%` | **MODERATE** | Struggle 1 & #6 · M100/M107/M112 Clean-Clone PBR Fallback & Sculpted Props | Wave 1-4 bulk KTX2 texture cook & regional biome clutter asset variety across all 31 regions remain open |
| `COMBAT_BOSSES_DUNGEONS` | Real-Time ACT Combat, Bosses & PCG Crypts (实时武学战斗、首领连战与地宫) | `97.0%` | **`88.0%`** | **`90.3%`** | `-12.0%` | `+6.8%` | **MODERATE** | M80/M83/M88/M106/M112 Outer Crypts, Kinesthetics & Camera Feel | Bespoke sculpted outer-boss rig meshes & multi-floor 3D subterranean crypt art diversity across all 10 outer crypts remain open |
| `LIVING_SOCIETY_ECONOMY` | 100k Society, Gastronomy, Supply Chain & Bounties (十万民生、神级庖厨、商道与御榜悬赏) | `97.0%` | **`86.0%`** | **`88.8%`** | `-14.0%` | `+8.3%` | **MODERATE** | M45/M48/M49/M105/M112 Wired Campaign, Exams & Live Mix Audio | Live Bevy UI quest-journal HUD & optional local GPU SLM weights behind the verified firewall remain open |
| `DUAL_VIEW_TOOLING` | Dual View Modes (Iso Play vs ArchViz Dev) & Authoring (双视角模式（等距实战/建筑运维）与开发工具链) | `99.5%` | **`94.0%`** | **`95.4%`** | `-6.0%` | `+4.1%` | **LOW** | Law 5 · M104/M110/M112 Portable WCAG Options, Story Scrim & Tooling | Dual-GPU 4090+8060S DX12 capture split & migrating legacy M0-M96 Rust beats to JSON specs remain open |
| `DUAL_TRUTH_QA_CRITICS` | Dual-Truth Critics, Tail-Risk Gates & Human Playtest (双重真值质检、尾险门禁与真人实玩) | `99.0%` | **`83.5%`** | **`87.4%`** | `-16.5%` | `+11.6%` | **MODERATE** | Law 1 · Dual-Truth V2 + Critic Advanced V3 (ADV-01..07) + M108 Playtest | 0 external independent human blind playtest sessions recorded yet across the 31-region client (live P99 recorder, intake CLI & Chinese volunteer guide ready; awaiting external human participants) |

### Prioritized Open Sub-Gaps (按深度短板排序的高杠杆待闭环缺口)

1. **`DUAL_TRUTH_QA_CRITICS`** (Depth `83.5%`, Gap `-16.5%`, `MODERATE`): 0 external independent human blind playtest sessions recorded yet across the 31-region client (live P99 recorder, intake CLI & Chinese volunteer guide ready; awaiting external human participants)  
   *ZH*: 31域客户端尚有0场外部独立真人盲测记录（P99实机录制、接入CLI与中文志愿指南已就绪，待外部真人参与）
2. **`WORLD_ATLAS_BREADTH`** (Depth `85.5%`, Gap `-14.5%`, `MODERATE`): Bespoke hand-authored exterior/interior architectural landmark variety across all 18 outer macro cities (R14-R31) remains open  
   *ZH*: 18座外域宏城(R14-R31)仍需补齐更多独立精雕建筑内外立面与地域特色变体
3. **`LIVING_SOCIETY_ECONOMY`** (Depth `86.0%`, Gap `-14.0%`, `MODERATE`): Live Bevy UI quest-journal HUD & optional local GPU SLM weights behind the verified firewall remain open  
   *ZH*: 仍缺Bevy实机列传任务志UI界面及防火墙后方的可选本地GPU小模型权重接入
4. **`ZEROCLIP_PHYSICS_SDF`** (Depth `86.5%`, Gap `-13.5%`, `MODERATE`): GPU skin-matrix readback for full 100k Tier-2 distant actors & live physics settling across all 18 outer-region interiors remain open  
   *ZH*: 十万Tier-2远景人群GPU蒙皮矩阵回读及18座外域宏城室内实时物理沉降仍待接通
5. **`COMBAT_BOSSES_DUNGEONS`** (Depth `88.0%`, Gap `-12.0%`, `MODERATE`): Bespoke sculpted outer-boss rig meshes & multi-floor 3D subterranean crypt art diversity across all 10 outer crypts remain open  
   *ZH*: 仍缺10座外域专属首领精雕骨骼网格及多层地下暗窟独立美术变体
6. **`CHARGEN_BIOMECH_V2`** (Depth `88.5%`, Gap `-11.5%`, `MODERATE`): Artist-sculpted skin pore/normal maps & full live swap of all 132 HM08 crowd instances onto bespoke 72-joint rigs remain open  
   *ZH*: 仍缺美术精雕皮肤毛孔法线贴图及132名HM08人群全量切换至72关节定制骨骼
7. **`ASSET_PBR_FIDELITY`** (Depth `89.5%`, Gap `-10.5%`, `MODERATE`): Wave 1-4 bulk KTX2 texture cook & regional biome clutter asset variety across all 31 regions remain open  
   *ZH*: Wave 1-4批量KTX2纹理烘焙及31域地域杂物道具变体仍待补齐
8. **`DUAL_VIEW_TOOLING`** (Depth `94.0%`, Gap `-6.0%`, `LOW`): Dual-GPU 4090+8060S DX12 capture split & migrating legacy M0-M96 Rust beats to JSON specs remain open  
   *ZH*: 双GPU 4090+8060S DX12分工捕获管线及将既有M0-M96 Rust巡演镜头迁移至JSON规格待完成

## 3. Monotonic Critic Ratchet Scorecard (`21/21` Axes — 单调棘轮质检记分牌)

- **Policy**: `jianghu_m101_monotonic_critic_policy` (anchor `M112`) · **Verdict**: **`PASS`** (`21/21` passed)

| Domain (维度) | Axis Metric (指标) | Measured (实测) | Locked Gate (门禁) | Margin (余量) | Status |
|---|---|---:|---:|---:|:---:|
| `visual_sota` | SOTA-Frontier Mean (前沿视觉均值) | `93.7/100` | `>= 92.6/100` | `+1.1` | **PASS** |
| `visual_sota` | Report-70 Tail-Risk SOTA (尾险视觉评分) | `89.5/100` | `>= 88.4/100` | `+1.1` | **PASS** |
| `visual_sota` | Worst Single-Frame SOTA (最差单帧评分) | `86.6/100` | `>= 86.4/100` | `+0.2` | **PASS** |
| `visual_sota` | Composite Photorealism (写实综合评分) | `94.7/100` | `>= 94.5/100` | `+0.2` | **PASS** |
| `visual_sota` | 12-Discipline Panel Score (十二科评审均值) | `95.18/100` | `>= 93.95/100` | `+1.23` | **PASS** |
| `visual_sota` | Domain Functional Expertise (专业领域功能达标率) | `98.12%` | `>= 96.63%` | `+1.49` | **PASS** |
| `visual_sota` | Visual + Track Defects (视觉与轨迹缺陷数) | `0 flags` | `<= 0 flags` | `+0` | **PASS** |
| `visual_sota` | SOTA Flagged Issues (SOTA标记异常数) | `0 issues` | `<= 0 issues` | `+0` | **PASS** |
| `zeroclip_v15` | Mid-Sit f19 Exact Tri Overlaps (入座中段精确穿模面) | `0 tris` | `<= 0 tris` | `+0` | **PASS** |
| `zeroclip_v15` | Seated f31 Exact Tri Overlaps (稳态就座精确穿模面) | `0 tris` | `<= 0 tris` | `+0` | **PASS** |
| `zeroclip_v15` | 32-Frame Cumulative Tri Overlaps (全程累计穿模面) | `0 tris` | `<= 0 tris` | `+0` | **PASS** |
| `zeroclip_v15` | 4x Swept-Capsule CCD Tunnels (4倍子步CCD隧穿数) | `0 tunnels` | `<= 0 tunnels` | `+0` | **PASS** |
| `zeroclip_v15` | 6-DoF Alpine Slope Settling PASS (6-DoF坡面落位通过数) | `5 props` | `>= 5 props` | `+0` | **PASS** |
| `zeroclip_v15` | 6-DoF Alpine Slope Test Cases (6-DoF坡面用例总数) | `5 props` | `>= 5 props` | `+0` | **PASS** |
| `asset_pbr_m100` | Wave 5A/5B Hero Total Tris (Wave5核心建筑总面数) | `115348 tris` | `>= 110348 tris` | `+5000` | **PASS** |
| `asset_pbr_m100` | Wave 5A/5B Max AR7 Drift (Wave5最大AR7尺度偏差) | `3.18%` | `<= 3.68%` | `+0.5` | **PASS** |
| `asset_pbr_m100` | Wave 5A/5B Grounded PASS GLBs (Wave5贴地通过资产数) | `7 GLBs` | `>= 7 GLBs` | `+0` | **PASS** |
| `unified_progress_ledger` | Honest Overall Completion (缺口折算综合完成度) | `8935 bps` | `>= 8935 bps` | `+0` | **PASS** |
| `unified_progress_ledger` | Worst-3 Pillar Tail Depth (最弱三项尾险深度) | `8500 bps` | `>= 8500 bps` | `+0` | **PASS** |
| `unified_progress_ledger` | Production Depth Mean (深度实装均值) | `8768 bps` | `>= 8768 bps` | `+0` | **PASS** |
| `unified_progress_ledger` | Open Critical Gaps (未闭环关键缺口数) | `0 gaps` | `<= 0 gaps` | `+0` | **PASS** |

## 4. Godot & Lore Governance Facts (`check_docs.py` & `check_status_freshness.py`)

- **Godot GUT Unit Test Baseline (GUT 单测基线)**: `4906` test definitions across `329` test files (`34` with `test_is_refcounted_not_node()`).
- **Separated Gate Architecture (双轨门禁结构)**:
  - **Godot Legacy Baseline**: `9` gates = `7` Python gates (`check_content`, `check_docs`, `check_gd`, `check_lab_boundary`, `check_project`, `check_rng`, `check_status_freshness`) + `--import` + GUT.
  - **Bevy/Unified Governance Plane**: `2` Python gates (`check_critic_ratchet`, `check_progress_sync`).
  - **Total `tools/check_*.py` on Disk**: `9` scripts (strictly disjoint + exhaustive partition).
- **Repository Knowledge Corpus (架构决策与报告)**: `52` ADRs (`docs/adr/*.md`) · `125` top-level aggregated reports (`reports/*.md`).
- **Live-Doc Gate/Roster Check**: `0` gate-count mismatch(es), `0` roster gap(s), `0` finding(s) across the 5 non-README live docs (`ROADMAP.md`, `RUN_TESTS.md`, `CLAUDE.md`, `PROJECT_CHARTER.md`, `docs/EXEC_PLAN.md`).

### Godot Lab `STATUS.md` Freshness (各 Lab 交接文档新鲜度)

| Lab | Commits Behind (落后代码提交) | Last STATUS SHA | Threshold | Status |
|---|---:|---|---:|:---:|
| `combat_lab` | `2` | `9819f457` | `<= 2` | **PASS** |
| `core_lab` | `0` | `1b0a664e` | `<= 2` | **PASS** |
| `crime_law_lab` | `0` | `0b360719` | `<= 2` | **PASS** |
| `loot_lab` | `2` | `9819f457` | `<= 2` | **PASS** |
| `skeleton_lab` | `1` | `073ca187` | `<= 2` | **PASS** |
| `world_tile_lab` | `0` | `2d10e8d7` | `<= 2` | **PASS** |

## 5. Unmerged Local Branch Inventory (`origin/main..HEAD` — 未合入本地分支提交清单)

- **Commit-Invariant Mode (提交不变模式 — 默认)**: Live `git` branch name, `HEAD` SHA, and `origin/main..HEAD` commit divergence are excluded from committed `UNIFIED_PROJECT_PROGRESS.md` so committing or squash-merging the dashboard never self-invalidates `--check`.
- **Live Branch Audit (实时分支分叉审计)**: Run `python tools/unified_progress_dashboard.py --include-live-git --stdout` (comparing against `origin/main`) to inspect live unmerged commits on any working branch.

## 6. Sibling Research Adoption & High-ROI Options Matrix (兄弟仓 74/75/76 号报告对照与高杠杆路线选项)

> Read-only cross-reference against `E:\Dev\Bevy\survival-lab-audit\reports\` (Reports `74`, `75`, `76`). All Jianghu pillar depths below are pulled live from the SSOT snapshot.

### 6.1 Verified Sibling Report Sources (兄弟仓源报告实测摘要)

| Report | Date | Source File | Availability | Live Extracted Highlights (源报告提取实测指标) |
|---|---|---|:---:|---|
| **Report 74** | `unavailable` | `74-frontier-dual-gpu-slm-acoustics-poc.md` | **UNAVAILABLE** | (report not present at path) |
| **Report 75** | `unavailable` | `75-swarm-v17-blakey-cinema-and-cc0-apose-chargen-v21.md` | **UNAVAILABLE** | (report not present at path) |
| **Report 76** | `unavailable` | `76-prod-v48-unified-progress-twomode-gameplay-and-gap-closure.md` | **UNAVAILABLE** | (report not present at path) |

### 6.2 Jianghu Current Baseline vs. Next High-ROI Options (行者江湖现状对照与高杠杆选项)

| Option / Capability (能力选项) | Sibling Anchor | Target Jianghu Pillar (对应支柱) | What Jianghu Already Has (现有基线) | High-ROI Next Option (下一步高杠杆收益) | Priority |
|---|---|---|---|---|:---:|
| **Zero-Recompile Spec Plane (`lisp_film` / JSON + `8/8` Law-5 Blocklist)** | Report 76 (W1) | `DUAL_VIEW_TOOLING` (`94.0%` depth) | `lisp_rules.rs` sim rules + compiled Rust `showcase.rs` rails & cuts; dual view-mode `[F10]` & `[F11]` | Hot-reload `< 0.5 ms` JSON/Lisp camera/weather/encounter spec plane with `8/8` Law-5 blocklist & last-known-good fallback | **P0 (Active M104)** |
| **Persistent User Options & Bidirectional HUD Menu** | Report 76 (W2) | `DUAL_VIEW_TOOLING` (`94.0%` depth) | Individual runtime hotkeys (`[F10]`/`[F11]`/`[F7]`/`[F9]`/`[F3]`) without unified persistent options struct/menu | Deterministic integer `UserOptions` persisted strictly on `E:` + bidirectional `[O]`/`[Esc]` HUD options menu | **P0 (Active M104)** |
| **`slm_acoustic_core` (3D OBVHS Acoustics + Dual-GPU `8060S` Async System-2 SLM)** | Report 74 & 76 (Q-020/Q-021) | `LIVING_SOCIETY_ECONOMY` (`86.0%` depth) | Offline `48 kHz` capture synth (`audio_synth.rs`, `ZoneTheme`, M78 wildlife cues) + deterministic 13-thinker desiring cohort | Real-time `< 0.04 ms` 3D OBVHS wall-occlusion/reverb DSP + non-blocking `8060S` SLM social dialogue behind `8/8` FNV-1a provenance firewall (0 System-1 stalls) | **P1 (Next Wave)** |
| **`rust_resident_dna v2.1` (`SynthesisOptions` + `45 deg` A-Pose Corrective Math)** | Report 75 & 76 (Phase 37) | `CHARGEN_BIOMECH_V2` (`88.5%` depth) | `64 B` pure-integer `ResidentDNA` (`132/132` unique), `song_citizen_72j_base.glb`, live `CharGenMorphWeights` | Port constraint-aware `SynthesisOptions` (`0/10k` wardrobe mismatches) & `45 deg` A-pose shoulder corrective math into pure-integer `resident_dna.rs`; keep sculpted/HM08 visual bar (do not replace with procedural bmesh placeholders) | **P1 (Next Wave)** |
| **`OnceLock` DXC Cache & Dual-GPU `4090 + 8060S` DX12 Parity** | Report 76 (§4 & §7.1) | `DUAL_VIEW_TOOLING` (`94.0%` depth) | Single-GPU capture pipeline (`bevy_capture.py` + `bevy_guard.py`) | Cache Windows DXC discovery via `std::sync::OnceLock`, enforce 2-pass `-9.0 dBFS` broadcast audio (`0` clip), and add `8060S` DX12 parity capture check | **P1 (Quick Win)** |
| **`Q-004` Deep Gameplay Arcs & West Lake / Qinghe Integration** | Report 76 (W3) | `LIVING_SOCIETY_ECONOMY` (`86.0%` depth) | `100k/20M` SoA, 48-commodity DAG, 4-stage culinary, banquets, bounty board + West Lake crossing & Qinghe tea-shop street gameplay | Reconcile & merge West Lake crossing / Qinghe tea-shop commits, then layer multi-chapter 31-region biopic campaign quests & inter-circuit famine/flood/smuggling crises | **P1 (Integration)** |
