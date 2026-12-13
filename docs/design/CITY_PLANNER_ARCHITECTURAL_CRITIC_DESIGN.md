# City Planner & Architectural Critic Design — 《平江图》城规与《营造法式》建筑双层评审器 (M68)

- **Date:** 2026-12-13
- **Methodology Standard:** Report-53 Zero-Sycophancy / Anti-Tautology Post-Assembly Forensics + Report-54 Microsecond Structural FEM (`DSM`) & Post-Assembly BVH Gate (`SceneBvh`)
- **Target Crate & Discipline:** `rust/crates/jianghu_world/src/city_arch_critic.rs` → registered as **Discipline #9 (`CITY_PLAN_ARCH_CRITIC`)** in `jianghu_sim::domain_reality` (`DomainAuditM53` & unified `tools/frame_review_qa.py --strict-gates`).

---

## 1. Why Existing Checks Are Not Enough (Anti-Tautology Mandate)

Jianghu already has `audit_interior_archviz` (50/50 cutaway rooms) and `audit_urban_planning_cs2` (basic Qinghe road/service checks). However, as Survival-Lab Report 53 demonstrated on WSSS Changi Airport, **scalar checks on generator input constants can pass 100% while the assembled 3D city still suffers from:**
1. **Floating or unbraced roof eaves / bridges** with no verified physical load path to ground foundations;
2. **Post-assembly geometric interpenetrations** between buildings, street props, stalls, canopies, trees, walls, and doorways across *all* 13 → 21 regions (not just indoor cutaway furniture);
3. **Urban morphology & civic accessibility gaps** — e.g. isolated districts lacking potable water wells, clinic/welfare access, or pedestrian graph connectivity without water-clipping;
4. **Fire-safety & Song urban hygiene violations** — timber inns/smithies packed without masonry firebreaks (`防火墙`) or fire-watch sightlines (`望火楼`), or smithy/tannery smoke upwind of academies/clinics;
5. **Horizon bleed & macro-spatial crowding** as we expand from 13 tightly packed hero zones inside `±248 m` out across the `24 km × 24 km` Song continent.

**Core Anti-Tautology Rule:** Every axis of `city_arch_critic.rs` inspects the **post-assembly `SettlementScene` geometry, `RegionRegistry` macro-layout, real building footprints, props, walls, rooms, stairs, bridges, and terrain heightfield** — NEVER hardcoding "pass" booleans or reading back generator intent flags!

---

## 2. Dual-Tier Critic Architecture (6 City Planner Axes + 6 Architectural Axes)

### Part A — City Planner Critic (`城规评审`, 6 Axes)

Historical & Modern Calibration: Northern Song *Pingjiang Tu* (`《平江图》` Suzhou canal-street grid), *Dongjing Menghua Lu* (`《东京梦华录》` Bianjing `御街 / 坊街 / 里巷` mixed-use wards), *Cities: Skylines II* urban accessibility, and modern 15-minute civic ergonomics.

| Axis | Code | What It Measures (Post-Assembly Truth) | Hard Pass Gate |
| :--- | :--- | :--- | :--- |
| **CP1. Street Hierarchy & Carriageway Clearance** | `city.street_hierarchy` | Measures clear unobstructed carriageway width along primary avenues (`御街 ≥ 5.5 m`), commercial streets (`坊街 ≥ 3.6 m`), and lanes (`里巷 ≥ 2.0 m`) by testing **all** placed outdoor solid props/buildings against road corridors via `SceneBvh`. | `0` primary artery blockages; clear ratio `≥ 92%` |
| **CP2. 15-Minute Civic & Welfare Accessibility** | `city.civic_access` | Computes real graph/walking distance from every residential quarter (`西坊民宅 / 东巷宅院` + every expanded region hub) to 6 essential Northern Song civic pillars: **Market/Food (`食肆`), Water/Canal (`水井/漕渠`), Clinic/Welfare (`回春堂/安济坊`), Education (`书院`), Law/Watch (`巡亭`), Bridge/Transit (`渡口/虹桥`)**. | Mean civic reach `≤ 120 m` (Qinghe) & `100%` pillar coverage (`6/6`) |
| **CP3. Canal-Bridge Hydrology & Graph Connectivity** | `city.hydrology_graph` | Builds a real walkable nav-graph across canal banks, bridges, docks, and mountain stairheads; verifies connected-component unity (no orphaned walkable plazas or unbridged canal banks) and verifies every bridge deck clears water level (`≥ 1.2 m` navigation headroom for canal barges). | `1` connected town core; bridge clearance `≥ 1.2 m`; `0` drowned buildings |
| **CP4. Song Firebreak & Nuisance Zoning** | `city.fire_zoning` | Checks real Euclidean separation between high-fire-risk timber workshops (`打铁铺 / 酒坊 / 灶房`) and quiet civic/heritage structures (`书院 / 藏经阁 / 回春堂`), verifies fire-bucket/water access within `45 m` of every forge/kitchen, and verifies minimum inter-building eave firebreaks (`≥ 1.2 m` clear gap between distinct non-courtyard shells). | `0` overlapping building shells; forge-to-academy/clinic separation `≥ 18 m`; water within `45 m` |
| **CP5. Urban Canopy, Plaza & Skyline Rhythm** | `city.canopy_skyline` | Computes real built-footprint ground coverage (`FAR` / lot coverage ratio), public open plaza proportion, focal landmark prominence (pagoda/bell-tower/main hall height exceeding surrounding residential eaves by `≥ 1.35×`), and ecological tree/garden presence. | Built coverage `15%–62%`; landmark dominance `≥ 1.35×` |
| **CP6. Macro-Continent Horizon Isolation & Expansion Readiness** | `city.horizon_isolation` | Audits all registered `RegionPackDescriptor` entries in `RegionRegistry`: verifies that newly expanded continent regions (`R14+`) sit cleanly outside the `HERO_HUB_HALF_M` (`±248 m`) perimeter with **minimum inter-region separation `≥ 1,200 m`** (zero visual horizon bleed between distant macro-biomes!) and valid terrain altitude (`y_mm > sea_level`). | `0` overlapping region bounds; `100%` of `R14+` packs maintain `≥ 1,200 m` isolation |

---

### Part B — Architectural Critic (`《营造法式》建筑评审`, 6 Axes)

Historical & Engineering Calibration: Li Jie's *Yingzao Fashi* (`《营造法式》` 1103 CE, 8-grade `材分` modular timber proportions), Survival-Lab Report 54 **Direct Stiffness Method (DSM) Structural Load-Path Verification**, **SceneBvh Zero-Interpenetration**, and *Never Too Small* / housing-agency human ergonomics.

| Axis | Code | What It Measures (Post-Assembly Truth) | Hard Pass Gate |
| :--- | :--- | :--- | :--- |
| **AR1. DSM Structural Load-Path & Cantilever Safety** | `arch.structural_dsm` | Constructs a genuine 2D/3D **Direct Stiffness Method (DSM)** timber/masonry structural frame model for every major building typology (single-storey hall, multi-storey *Qinghe Winehouse* `抬梁式` timber frame, *Hongqiao* woven timber arch bridge, *Shaolin/Leifeng* multi-eave pagoda, *Huashan/Emei* cliff pavilion). Solves `K · u = f` under gravity + Song tile roof dead load + alpine snow/monsoon wind load, computing deflection `δ / L` and Factor of Safety (`FoS = σ_allow / σ_max`). Also runs an **injected negative-control test** (unbraced floating eave MUST fail with `FoS < 1.0`) proving the solver is non-tautological! | Every real building & bridge achieves `FoS ≥ 1.50` & `δ/L ≤ 1/250`; negative control fails (`FoS < 1.0`) |
| **AR2. Post-Assembly `SceneBvh` Zero-Interpenetration** | `arch.bvh_clearance` | Inserts all building walls, exterior hero landmarks, solid interior/exterior props, and doorway clear volumes into `SceneBvh` (`O(N log N)` AABB BVH) and queries **all** overlapping solid pairs. Flags wall-prop clipping, prop-prop solid overlaps (`> 40 mm` penetration), and doorway/stair egress blockages across *all* regions. | `0` indoor wall clips; `0` doorway/stair blocks; exterior solid overlap rate `< 1.5%` (trending to `0`) |
| **AR3. Enclosure, Cutaway Integrity & Weatherproofing** | `arch.enclosure_roof` | Distinguishes intentional cutaway gameplay interiors (clearly flagged in `BuildingDef`) from full-shell structures; verifies walls form closed perimeters around rooms, roof footprints shelter interior timberwork with proper eave overhang (`≥ 0.35 m`), and rain/sun shelters exist for market stalls. | `100%` room perimeter closure; `0` accidental unroofed shells |
| **AR4. Human Ergonomics, Stairs & Doorway Geometry** | `arch.ergonomics` | Audits every walkable room (`1F–3F`), staircase, and doorway against human anthropometrics (`1.72 m` adult): minimum ceiling height `≥ 2.8 m`, clear doorway width `≥ 1.10 m`, minimum habitable span `≥ 2.4 m`, stair riser/tread slope `≤ 42°` (`rise/run ∈ [0.45, 0.90]`), and headroom `≥ 2.2 m`. | `100%` rooms & stairs ergonomic (`0` claustrophobic/unclimbable traps) |
| **AR5. Fenestration, Daylighting & Functional Acoustic Zoning** | `arch.daylight_zoning` | Verifies every habitable cutaway room has daylight windows and/or Song lanterns/braziers (no pitch-black boxes), checks functional furniture staging (beds in bedrooms, anvils in smithies, medicine cabinets in apothecaries, hearths vented), and flags noisy/smoky hearths placed directly inside sleeping chambers. | `100%` lit rooms; `100%` functionally staged; `0` hearth-in-bedroom conflicts |
| **AR6. Terrain Grounding, Foundation Plinth & `材分` Proportion** | `arch.grounding_caifen` | Samples `SettlementScene::terrain_height_at` at all 4 corners of every building footprint and hero prop base to measure max corner hover/burial delta (`|y_corner - y_foundation|`), verifying stone plinth (`台基`) absorption covers sloped terrain without floating corners; verifies *Yingzao Fashi* `材` height-to-width ratio (`1.50:1 ± 0.05`) and eaves-to-wall proportion. | `0` uncompensated floating building corners (`plinth_margin ≥ slope_delta`); `材` ratio `∈ [1.45, 1.55]` |

---

## 3. Verification & Reporting Pipeline Integration

1. **Standalone CLI & Action (`M68`):**
   - `jianghu_bench --m68-city-arch-critic`
   - `tools/bevy_dev.ps1 -Action CityArchCriticM68`
   - Emits a structured 12-axis breakdown (`CP1–CP6` + `AR1–AR6`), exact `SceneBvh` part/query timings, exact `DsmTrussSolver` deflections & `FoS` per structure (plus negative-control verification), and deterministic `StateHash`.
2. **Automatic Unified QA Enforcement (`DomainAuditM53` + `frame_review_qa.py --strict-gates`):**
   - Registered as **Discipline #9 (`CITY_PLAN_ARCH_CRITIC`)** in `jianghu_sim::domain_reality` alongside **Discipline #8 (`ANTHRO_ETHIC_LIFE`)**.
   - Every future showcase render (`ShowcaseM68`, `ShowcaseM69`, …) runs **Photorealism + 9-Axis SOTA Visual Critic + All 9 Domain/Anthro/City-Arch Disciplines** in a single non-bypassable gate!
3. **Zero-Regression Contract:**
   - Pure Rust, zero external physics crate required for the headless `jianghu_world` compile-time gate, `< 5 ms` total execution time in release mode, `100%` bit-exact deterministic across runs and platforms.
