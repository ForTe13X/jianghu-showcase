# Xingzhe Jianghu — Unified Project Progress, Governance & Options Dashboard (`全仓统一进度、治理与选项总览`)

> **Auto-Generated Single-Source-of-Truth Dashboard (机器直采统一总览 — 零硬编码百分比)**  
> Generated deterministically by `tools/unified_progress_dashboard.py` directly from live JSON SSOT, monotonic critic ratchet reports, anti-drift gates, Godot/Lore governance measurements, git commit history, and read-only sibling research reports.

## 1. Executive Governance & Progress Verdict (综合治理与进度结论)

- **Repo-Wide Overall Verdict (全仓综合状态)**: **`PASS`** — PASS — All 5/5 core governance gates and all live docs green (`通过 — 全仓 5/5 核心治理门禁与活文档零漂移`)
- **Core Governance Gates Verdict (核心门禁结论)**: **`PASS`** (`5/5` core gates green)
- **Bevy 3D Honest Full-Game Completion (缺口折算综合完成度)**: **`87.8%`** (`8782 bps`) | **Unclosed Gap (待闭环缺口)**: **`12.2%`** (`1218 bps`)
- **Breadth vs. Depth Anti-Greenwashing Guard (表层广度 vs 深度实装防虚高)**: Breadth `97.6%` vs. Depth `86.1%` | Worst-3 Tail `82.8%` | Proxy Inflation Guard `+9.7%` | Open Gaps: **`0` Critical · `0` High · `7` Moderate · `1` Low**
- **Deterministic Provenance (确定性溯源锚点)**: Milestone `M111` · Snapshot `StateHash` `ba0680f66c9f6c62` · Formula `0.40*DepthMean + 0.35*Worst3Depth + 0.25*BreadthMean` · Dashboard Digest `3042c70eac922584`
- **World Atlas Coverage (九州版图与可玩域)**: `23/23` circuits (`100.0%` geo), `31/31` playable regions, AR7 `86/86`, `19` quest pins

| Governance Surface (治理平面) | Live Gate / Source (实测来源) | Status (状态) | Measured Evidence (实测证据) |
|---|---|:---:|---|
| **SSOT Progress Anti-Drift** (进度防漂移) | `tools/check_progress_sync.py` | **`PASS`** | `4` checks passed, `0` drift violation(s); hash `ba0680f66c9f6c62` |
| **Monotonic Critic Ratchet** (单调棘轮质检) | `tools/check_critic_ratchet.py` + `tools/critic_policy.json` | **`PASS`** | **`21/21`** locked axes passed (`0` parse error(s), `0` downgrade error(s)) |
| **Godot Lab STATUS Freshness** (Lab交接新鲜度) | `tools/check_status_freshness.py` | **`PASS`** | `6` lab(s), threshold `2`, `0` stale |
| **Godot vs. Bevy Gate Reconciliation** (双轨门禁分界) | `tools/check_docs.py` (gates & roster) | **`PASS`** | Godot `9` gates (`7` Py + `--import` + GUT) + Bevy/Unified `2` Py gates; `0` gate finding(s), `0` roster gap(s) |
| **Live-Doc Number Scan (Full)** (活文档全量数字扫描) | `tools/check_docs.py` (`6` docs) | **`PASS`** | `0` total finding(s) (`0` in non-README docs, `0` pre-existing in `README.md`) |

## 2. Bevy 3D Eight-Pillar Progress Ledger (`M111` SSOT — 八大支柱诚实进度)

| Pillar Code (支柱) | Title (EN / 中文) | Breadth | Depth | Effective | Depth Gap | Overstate | Severity | Report-70 Ref | Open Sub-Gaps (待闭环子缺口) |
|---|---|---:|---:|---:|---:|---:|:---:|---|---|
| `WORLD_ATLAS_BREADTH` | World Geography, 23 Circuits & Cutaway Interiors (大宋二十三路版图与建筑室内剖面) | `100.0%` | **`83.5%`** | **`87.6%`** | `-16.5%` | `+12.4%` | **MODERATE** | Struggle 1 · Absorption Gap (M102 + M111 West Lake & Qinghe) | Live 3D Bevy cutaway mesh streaming for the 18 outer macro interiors remains open (currently verified in deterministic world/BFS/prop kernel) |
| `CHARGEN_BIOMECH_V2` | Character Diversity, Rig Fidelity & Biomechanics (角色多样性、骨骼精度与仿生步态) | `97.5%` | **`87.5%`** | **`90.0%`** | `-12.5%` | `+7.5%` | **MODERATE** | Report 70 §3.1 & Report 75 · M98/M103/M106/M111 CharGen & Fitted Cast | Artist-sculpted pore/normal maps & live swap of 132 HM08 instances onto song_citizen_72j_base.glb remain open |
| `ZEROCLIP_PHYSICS_SDF` | Exact Zero-Clip Geometry & Whole-Scene Physics (精确零穿模与全场景刚柔物理) | `95.0%` | **`86.0%`** | **`88.3%`** | `-14.0%` | `+6.8%` | **MODERATE** | Struggle 2-3 · Law 4 (M99 v14/v15 + M109/M111 Live 60Hz Crowd) | GPU skin-matrix readback for full 100k Tier-2 distant actors & all 18 outer-region interiors remain open |
| `ASSET_PBR_FIDELITY` | 3D Asset Sculpting, PBR Surfaces & Botaniq Flora (3D资产精雕、PBR材质与植被生态) | `98.5%` | **`88.0%`** | **`90.6%`** | `-12.0%` | `+7.9%` | **MODERATE** | Struggle 1 & #6 · M100/M107/M111 Hero GLB, KTX2 & Qinghe Roofs/Flora | Wave 1-4 bulk KTX2 texture cook & distant clutter LODs remain open |
| `COMBAT_BOSSES_DUNGEONS` | Real-Time ACT Combat, Bosses & PCG Crypts (实时武学战斗、首领连战与地宫) | `96.0%` | **`86.0%`** | **`88.5%`** | `-14.0%` | `+7.5%` | **MODERATE** | M80/M83/M88/M106 Outer Bosses & Crypts Audit | Live 3D Bevy subterranean crypt level-streaming & bespoke sculpted outer-boss rig meshes remain open |
| `LIVING_SOCIETY_ECONOMY` | 100k Society, Gastronomy, Supply Chain & Bounties (十万民生、神级庖厨、商道与御榜悬赏) | `96.0%` | **`84.0%`** | **`87.0%`** | `-16.0%` | `+9.0%` | **MODERATE** | M45/M48/M90/M92/M95/M105 & Report-74 Audit | Live Bevy UI quest-journal HUD & optional local GPU SLM weights behind the verified firewall remain open |
| `DUAL_VIEW_TOOLING` | Dual View Modes (Iso Play vs ArchViz Dev) & Authoring (双视角模式（等距实战/建筑运维）与开发工具链) | `99.5%` | **`93.0%`** | **`94.6%`** | `-7.0%` | `+4.9%` | **LOW** | Law 5 · Zero-Recompile Spec Plane & M104/M106/M110/M111 Guoman UI | Dual-GPU 4090+8060S DX12 capture split & migrating legacy M0-M96 Rust beats to JSON specs remain open |
| `DUAL_TRUTH_QA_CRITICS` | Dual-Truth Critics, Tail-Risk Gates & Human Playtest (双重真值质检、尾险门禁与真人实玩) | `98.0%` | **`81.0%`** | **`85.3%`** | `-19.0%` | `+12.8%` | **MODERATE** | Law 1 · Tail-Risk + Ratchet + M101/M108 Playtest | 0 external independent human blind playtest sessions recorded yet across the 31-region client (live recorder, intake CLI & Chinese volunteer guide ready; awaiting external human participants) |

### Prioritized Open Sub-Gaps (按深度短板排序的高杠杆待闭环缺口)

1. **`DUAL_TRUTH_QA_CRITICS`** (Depth `81.0%`, Gap `-19.0%`, `MODERATE`): 0 external independent human blind playtest sessions recorded yet across the 31-region client (live recorder, intake CLI & Chinese volunteer guide ready; awaiting external human participants)  
   *ZH*: 31域客户端尚有0场外部独立真人盲测记录（实机录制、接入CLI与中文志愿指南已就绪，待外部真人参与）
2. **`WORLD_ATLAS_BREADTH`** (Depth `83.5%`, Gap `-16.5%`, `MODERATE`): Live 3D Bevy cutaway mesh streaming for the 18 outer macro interiors remains open (currently verified in deterministic world/BFS/prop kernel)  
   *ZH*: 18座外域宏城室内的Bevy实机3D剖面网格流式加载待接通（当前已由确定性世界与BFS/家具核实证）
3. **`LIVING_SOCIETY_ECONOMY`** (Depth `84.0%`, Gap `-16.0%`, `MODERATE`): Live Bevy UI quest-journal HUD & optional local GPU SLM weights behind the verified firewall remain open  
   *ZH*: 仍缺Bevy实机列传任务志UI界面及防火墙后方的可选本地GPU小模型权重接入
4. **`COMBAT_BOSSES_DUNGEONS`** (Depth `86.0%`, Gap `-14.0%`, `MODERATE`): Live 3D Bevy subterranean crypt level-streaming & bespoke sculpted outer-boss rig meshes remain open  
   *ZH*: 仍缺地下暗窟的Bevy实机3D关卡流式加载与外域专属首领精雕骨骼网格
5. **`ZEROCLIP_PHYSICS_SDF`** (Depth `86.0%`, Gap `-14.0%`, `MODERATE`): GPU skin-matrix readback for full 100k Tier-2 distant actors & all 18 outer-region interiors remain open  
   *ZH*: 十万Tier-2远景人群GPU蒙皮矩阵回读及18座外域宏城室内零穿仍待接通
6. **`CHARGEN_BIOMECH_V2`** (Depth `87.5%`, Gap `-12.5%`, `MODERATE`): Artist-sculpted pore/normal maps & live swap of 132 HM08 instances onto song_citizen_72j_base.glb remain open  
   *ZH*: 仍缺美术精雕皮肤毛孔法线贴图及132名HM08人群实机切换至song_citizen_72j_base.glb
7. **`ASSET_PBR_FIDELITY`** (Depth `88.0%`, Gap `-12.0%`, `MODERATE`): Wave 1-4 bulk KTX2 texture cook & distant clutter LODs remain open  
   *ZH*: Wave 1-4批量KTX2纹理烘焙与远景杂物LOD仍待补齐
8. **`DUAL_VIEW_TOOLING`** (Depth `93.0%`, Gap `-7.0%`, `LOW`): Dual-GPU 4090+8060S DX12 capture split & migrating legacy M0-M96 Rust beats to JSON specs remain open  
   *ZH*: 双GPU 4090+8060S DX12分工捕获管线及将既有M0-M96 Rust巡演镜头迁移至JSON规格待完成

## 3. Monotonic Critic Ratchet Scorecard (`21/21` Axes — 单调棘轮质检记分牌)

- **Policy**: `jianghu_m101_monotonic_critic_policy` (anchor `M111`) · **Verdict**: **`PASS`** (`21/21` passed)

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
| `unified_progress_ledger` | Honest Overall Completion (缺口折算综合完成度) | `8782 bps` | `>= 8782 bps` | `+0` | **PASS** |
| `unified_progress_ledger` | Worst-3 Pillar Tail Depth (最弱三项尾险深度) | `8283 bps` | `>= 8283 bps` | `+0` | **PASS** |
| `unified_progress_ledger` | Production Depth Mean (深度实装均值) | `8612 bps` | `>= 8612 bps` | `+0` | **PASS** |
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
| **Report 74** | `2026-12-14` | `74-frontier-dual-gpu-slm-acoustics-poc.md` | **READ-ONLY OK** | 32-source OBVHS acoustics mean `0.0395 ms`; 128-source ceiling `0.1441 ms`; 1,000 concurrent NPCs `0.604 ms`; SLM firewall `8/8` blocked (`800/800` hostile, `0` FP); Latency-cliff ablation `0 / 600` stalls at `60.0 FPS` |
| **Report 75** | `2026-12-15` | `75-swarm-v17-blakey-cinema-and-cc0-apose-chargen-v21.md` | **READ-ONLY OK** | `ResidentDNA v2.1` `1M` synth `239.716 ms` (`64 B`, `SynthesisOptions`); Constraint coherence `0/10,000` male skirt/heel mismatches; CC0 45-deg A-pose GLB audit `22/22` PASS (`apose45=True`); Zero-sliver OGC `f108` `1,315 -> 0` overlap tris |
| **Report 76** | `2026-12-15` | `76-prod-v48-unified-progress-twomode-gameplay-and-gap-closure.md` | **READ-ONLY OK** | Master Critic `124 / 124 PASS` (Harmonic `96.18 / 100`); Sibling Report-70 Net `74.8%` (`90.6%` Raw - `15.7%` Gaps); `lisp_film` spec plane (`8/8` blocklist, `< 0.5 ms` hot-reload); P1 quick-win: `OnceLock` DXC path cache (`adapter.rs`) |

### 6.2 Jianghu Current Baseline vs. Next High-ROI Options (行者江湖现状对照与高杠杆选项)

| Option / Capability (能力选项) | Sibling Anchor | Target Jianghu Pillar (对应支柱) | What Jianghu Already Has (现有基线) | High-ROI Next Option (下一步高杠杆收益) | Priority |
|---|---|---|---|---|:---:|
| **Zero-Recompile Spec Plane (`lisp_film` / JSON + `8/8` Law-5 Blocklist)** | Report 76 (W1) | `DUAL_VIEW_TOOLING` (`93.0%` depth) | `lisp_rules.rs` sim rules + compiled Rust `showcase.rs` rails & cuts; dual view-mode `[F10]` & `[F11]` | Hot-reload `< 0.5 ms` JSON/Lisp camera/weather/encounter spec plane with `8/8` Law-5 blocklist & last-known-good fallback | **P0 (Active M104)** |
| **Persistent User Options & Bidirectional HUD Menu** | Report 76 (W2) | `DUAL_VIEW_TOOLING` (`93.0%` depth) | Individual runtime hotkeys (`[F10]`/`[F11]`/`[F7]`/`[F9]`/`[F3]`) without unified persistent options struct/menu | Deterministic integer `UserOptions` persisted strictly on `E:` + bidirectional `[O]`/`[Esc]` HUD options menu | **P0 (Active M104)** |
| **`slm_acoustic_core` (3D OBVHS Acoustics + Dual-GPU `8060S` Async System-2 SLM)** | Report 74 & 76 (Q-020/Q-021) | `LIVING_SOCIETY_ECONOMY` (`84.0%` depth) | Offline `48 kHz` capture synth (`audio_synth.rs`, `ZoneTheme`, M78 wildlife cues) + deterministic 13-thinker desiring cohort | Real-time `< 0.04 ms` 3D OBVHS wall-occlusion/reverb DSP + non-blocking `8060S` SLM social dialogue behind `8/8` FNV-1a provenance firewall (0 System-1 stalls) | **P1 (Next Wave)** |
| **`rust_resident_dna v2.1` (`SynthesisOptions` + `45 deg` A-Pose Corrective Math)** | Report 75 & 76 (Phase 37) | `CHARGEN_BIOMECH_V2` (`87.5%` depth) | `64 B` pure-integer `ResidentDNA` (`132/132` unique), `song_citizen_72j_base.glb`, live `CharGenMorphWeights` | Port constraint-aware `SynthesisOptions` (`0/10k` wardrobe mismatches) & `45 deg` A-pose shoulder corrective math into pure-integer `resident_dna.rs`; keep sculpted/HM08 visual bar (do not replace with procedural bmesh placeholders) | **P1 (Next Wave)** |
| **`OnceLock` DXC Cache & Dual-GPU `4090 + 8060S` DX12 Parity** | Report 76 (§4 & §7.1) | `DUAL_VIEW_TOOLING` (`93.0%` depth) | Single-GPU capture pipeline (`bevy_capture.py` + `bevy_guard.py`) | Cache Windows DXC discovery via `std::sync::OnceLock`, enforce 2-pass `-9.0 dBFS` broadcast audio (`0` clip), and add `8060S` DX12 parity capture check | **P1 (Quick Win)** |
| **`Q-004` Deep Gameplay Arcs & West Lake / Qinghe Integration** | Report 76 (W3) | `LIVING_SOCIETY_ECONOMY` (`84.0%` depth) | `100k/20M` SoA, 48-commodity DAG, 4-stage culinary, banquets, bounty board + West Lake crossing & Qinghe tea-shop street gameplay | Reconcile & merge West Lake crossing / Qinghe tea-shop commits, then layer multi-chapter 31-region biopic campaign quests & inter-circuit famine/flood/smuggling crises | **P1 (Integration)** |
