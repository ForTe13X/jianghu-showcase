# SOTA-Frontier Visual Critic, Domain-Expertise Reality Check & Sacred Mountain Ordeal Design Study (M53–M55)

- **Date**: 2026-12-13
- **Core Design Principle**: **5-Axis Pareto Frontier Balance** — never pursue any single axis blindly at the expense of the others:
  1. **Frontier Visual Quality** (photometric AgX PBR, atmospheric perspective, geological grandeur, micro-to-macro texture coherence).
  2. **Extreme Craft Perfection** (*Yingzao Fashi* joinery proportions, zero clipping, zero pop-in, historically accurate Northern Song iconography & materials).
  3. **Gameplay Constraints** (unambiguous combat & traversal silhouettes, fair telegraph windows `>= 300 ms`, clear camera sightlines, zero soft-locks or cheap deaths).
  4. **User Experience (UX)** (low HUD clutter `< 24%` screen coverage, crisp typography across `ZH / Bilingual / EN`, zero motion-sickness camera spin, emotional pacing of tension → rest → awe).
  5. **Real-Time Efficiency** (`100K` `SimWorld` `p50 < 0.35 ms/tick`, 60 Hz GPU headroom on RTX 4090, bounded memory & asset-bake turnaround).

---

## 1. SOTA-Frontier Visual Critic (`tools/sota_visual_critic.py`)

Prior CV QA (`frame_review_qa.py`) measured 4 low-level signals (Laplacian variance, flat tiles, saturation, luminance spread) and applied identical thresholds to both 3D landscapes and 2D modal overlays (`KeyC`/`KeyM`). The M53 SOTA Visual Critic advances to an **8-Axis Cinematography, PBR & Gameplay-Clarity Critic** with **automatic scene-class detection** (`3D World` vs `Modal UI Overlay`) and **ROI-ranked remediation triage**:

| # | Axis | What It Measures | Why It Matters (Pareto Balance) |
|---|---|---|---|
| 1 | **Depth & Atmospheric Perspective** | Vertical aerial-perspective gradient (upper-third distant haze/blue-shift vs foreground contrast), horizon composition balance, macro relief spread | Prevents "miniature toy diorama" look; directly quantifies mountain grandeur and nature reverence |
| 2 | **Multi-Scale PBR Coherence** | 3-octave Laplacian pyramid balance (`1×` micro grain, `2×` meso architecture, `4×` macro form) + physical albedo legality (`p02 >= 12`, `p98 <= 246`, non-plastic micro-to-macro ratio) | Penalizes BOTH flat cartoon plastic AND harsh over-sharpened static noise |
| 3 | **Filmic Lighting & Chiaroscuro** | Key-to-fill ratio, shadow chromaticity (cool sky-bounce vs muddy black crush), AgX highlight shoulder smoothness, Song mineral color harmony | Guards against blown sky whiteouts, crushed charcoal indoors, and neon oversaturation |
| 4 | **Gameplay Silhouette & Readability** | Central action ROI (`24%..76%` viewport) figure-ground contrast, local edge salience around the hero, non-washout VFX balance | Ensures photorealistic shadows/fog NEVER hide enemies, cliffs, chains, or player posture |
| 5 | **Structural & Botanical Craft** | Sobel orientation anisotropy (orthogonal Song eaves/columns vs jitter) + organic green/earth chromatic dispersion (real foliage vs uniform flat green) | Separates authentic architecture & living botany from procedural noise or flat polygons |
| 6 | **HUD Ergonomics & Non-Occlusion** | Perimeter HUD density estimate & central viewport openness (for 3D frames) or balanced silk-frame texture/contrast density (for Modal UI `KeyC`/`KeyM`) | Prevents AAA-bloat HUD clutter while grading `KeyC`/`KeyM` on real UX typography & silk-panel craftsmanship |
| 7 | **Temporal Stability & Pop-In Guard** | Sequence-level frame-0-vs-median stability, sudden luma/saturation whip detection across consecutive keyframes | Catches frame-0 texture pop-in, LOD snaps, and auto-exposure flicker automatically |
| 8 | **Efficiency-Weighted Pareto Index** | Combines visual quality with `track_log.jsonl` anomaly rate (`0` target), capture FPS, and grounding accuracy | Flags diminishing-returns visual tweaks that degrade playability or frame rate |

Each frame receives an `S / A / B / C / F` grade and feeds an automated **Top-5 Highest-ROI Fix Queue** ranked by `ROI = (DefectSeverity × VisualImpact × GameplayWeight) / EstimatedCost`.

---

## 2. Domain-Expertise Reality Check (`jianghu_sim::domain_reality`)

Pure software unit tests verify that code does not crash; **Domain-Expertise Reality Checks** verify that the simulated Northern Song world obeys **real physical, historical, physiological, and game-design laws** across **7 specialist disciplines**:

1. **Geomorphology & Alpine Ecology**:
   - Real SRTM elevation range (`>= 5,000 m` across Empire DEM), hydraulic-erosion diversity ($H'_{biome} >= 1.5$, $H'_{tree} >= 1.5$), granite sheer-face vs subtropical karst/basalt differentiation, adiabatic temperature lapse (`~6.5°C / 1,000 m`), and vertical vegetation zonation (`broadleaf → conifer → alpine krummholz/scree → cloud-sea/snow`).
2. **Northern Song Architecture & Urban Ergonomics (`《营造法式》` & `《平江图》`)**:
   - Building clearance & multi-storey vertical spacing (`>= 3.0 m` storey height), bridge camber, street width sufficient for carriages (`>= 4.5 m`), zero doorway traps, and *Yingzao Fashi* `3:2` structural timber proportion compliance.
3. **Historical Economy, Logistics & Material Conservation (`《元丰九域志》` & Base-Stock)**:
   - Yuanfeng rice price vs *Hegu* daily wage affordability (`1 day wage >= 1.2 dou rice`), strict BoM mass conservation (`0` phantom crafting), zero bullwhip overshoots across shocks, and realistic transport lead-time ordering (`post-road < canal < mountain-porterage < maritime`).
4. **Human Physiology, Biomechanics & Mountaineering Ergonomics**:
   - Circadian & aging commonsense (`0` violations across `32` live residents + cohort), altitude chill & slope exertion scaling monotonically with grade/elevation, rest-shrine recovery rate (`>= 3×` climb burn), and fair stamina reserves so steep climbs feel arduous yet completable (`18..90 s` playable ascent time, never a punishing 2-hour slog).
5. **Martial Arts & Gameplay Combat Fairness**:
   - Boss/enemy telegraph windows (`>= 300 ms` human reaction margin), player-vs-boss TTK balance, Qi regeneration vs skill cost sustainability, and indoor/outdoor + window-breach mount/elevation safety invariants (`0` leaks).
6. **Cultural, Literary & Aesthetic Authenticity (Song *Guofeng* Guardrail)**:
   - Tasteful *Guofeng* dignity strictly outscores gaudy/licentious excess (`dignified > gaudy`), 23-circuit `《元丰九域志》` census & `商税` alignment, authentic Song gastronomy (`36` creations across `6` categories) & classical sect nomenclature (`武当 / 华山 / 峨眉 / 丐帮 / 少林 / 大理`).
7. **5-Axis Pareto Balance Auditor**:
   - Explicitly guards against *over-realism harming gameplay* or *visual perfection breaking 60 Hz*: enforces `100K` `SimWorld` `p50 < 0.40 ms/tick` (leaving `> 97%` CPU budget for rendering/AI), deterministic replay (`1T == MT`), zero unbounded queues, and zero gameplay soft-locks.

---

## 3. Sacred Mountain Grandeur & Climbing Ordeal Blueprint (M54–M55)

### A. Mt. Huashan (`华山 · 千尺幢 · 苍龙岭 · 华山派剑宗`, Region 10)
- **Geological Identity**: Pale Mesozoic **biotite-granite sheer fault-block monoliths** (`花岗岩绝壁`), razor-narrow knife-edge ridge **`苍龙岭` (Canglongling)** with plunging drops on both flanks, near-vertical rock-cut stone stair gorge **`千尺幢`** lined with forged iron chain bollards (`铁索`), wind-twisted *Pinus armandii* cliff pines (`迎客苍松`), red cliffside epigraphy (`“天下第一险”`), and the cantilevered **`回心亭` (Turn-Back-Heart Rest Pavilion)** with warm ginger-tea braziers.
- **Menpai Compound (`华山派 · 有所不为轩 · 剑气坪 · 思过崖`)**: Crowning the `38 m` granite summit — dark-slate pitched timber Sword Hall, towering carved granite **Huashan Sword Stele (`华山剑碑`)**, hanging bronze mountain bell, and sheer cliff-edge meditation terrace (`思过崖`) gazing across endless misty granite peaks.

### B. Mt. Emei (`峨眉山 · 清音洗象池 · 舍身崖 · 峨眉派金顶华藏寺`, Region 11)
- **Geological & Ecological Identity**: Lush Sichuan subtropical-to-subalpine massif — misty mossy bamboo/cedar stone stairs (`九十九道拐`), carved stone incense stupas (`洗象池石经幢`), **`洗象池` (Elephant-Bathing Pool)** tranquil turquoise mountain spring terrace, sheer **`舍身崖` (Cliff of Self-Sacrifice)** hanging over a billowing volumetric **Golden Sea of Clouds (`金顶云海`)** with faint atmospheric **Brocken Spectre / Buddha's Halo (`佛光`)** optical glory ring!
- **Menpai Compound (`峨眉派 · 金顶华藏寺 · 卧云庵`)**: Crowning the `42 m` summit — gleaming gilded-bronze-tiled *Yingzao Fashi* Golden Summit sanctuary (`华藏金顶`), carved white-marble balustrades, smoking bronze incense *ding*, and 360° sea-of-clouds panorama evoking profound awe and reverence for nature.

### C. The Mountain-Climbing Ordeal Engine (`jianghu_sim::mountain_ordeal`)
- **Authentic Arduousness × Zero Cheap Frustration (Pareto-Balanced)**:
  - **Climbing Grip & Slope Exertion (`登攀体力`)**: grades `> 25°` drain grip proportionally; grasping iron chains (`铁索`) or cycling *Qinggong* breath (`吐纳`) slows burn by `50%`.
  - **Altitude Chill & Katabatic Crosswinds (`高寒风凛 / 绝岭横风`)**: exposed ridges (`苍龙岭`, `舍身崖`) pulse deterministic crosswind gusts that visibly sway banners/pines and nudge lateral footing — countered by iron-chain anchor, ginger-tea/liquor culinary warmth, or *Qi* circulation.
  - **Pilgrim Rest Shrines (`回心亭 / 洗象池`)**: stepping onto a mountain pavilion brazier rapidly restores grip, warms chill, plays serene wind + distant bronze-bell audio, and logs poetic Song travel reflections.
  - **Iron-Chain Ledge Catch (`铁索稳身`)**: losing grip near a precipice triggers an automatic dramatic chain/ledge catch (`-8%` stamina, zero instant-death ragdoll frustration).
  - **Summit Awe & Reverence (`登临绝顶 · 心境澄明`)**: reaching Huashan Sword Terrace or Emei Golden Summit after genuine climb exertion awards a lasting **Reverence Resonance** buff (`+Qi regen`, `+Conatus` joy uplift, soaring crane cry & temple bell).
