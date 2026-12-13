# Survival-Lab Physics Solver Study & Stratified 4-Tier Adoption Plan for 行者江湖 (Jianghu)

- **Date:** 2026-12-13
- **Research Source (Read-Only):** `E:\Dev\Bevy\survival-lab-audit` — specifically:
  - `reports/54-physics-solver-gain-and-leverage-poc.md` (`poc_solver_bench.rs` & `poc_physics_results.json`)
  - `reports/33-nedo-vbd-ogc-sewing-cloth-poc.md`
  - `bevy-survival-lab/crates/bevy_client/src/assembly_view/cloth_sim.rs`
- **Target Hardware:** AMD Ryzen AI MAX+ 395 (`16C/32T` Zen 5) + RTX 4090, `Bevy 0.18+`, pure-Rust headless `jianghu_core` / `jianghu_world` / `jianghu_sim` isolation.

---

## 1. Executive Synthesis: High-Leverage Physics vs. Anti-Leverage Traps

Survival-Lab Report 54 empirically benchmarked 5 real Rust physics experiments on identical Zen 5 silicon. Its headline discovery maps **1-to-1** onto 行者江湖's exact architecture (`100K`–`20M` logical Northern Song citizens in pure fixed-point SoA + dense cutaway Song towns + sacred mountains + maritime harbor):

1. **Tier P0 — "Physics-as-a-PCG-Compiler & Critic" (`0.000 ms` Runtime Cost, 10/10 Immediate ROI):**
   - **Direct Stiffness Method (DSM) Structural Frame/Truss Verifier (`Exp 4`, `1.4–15.2 µs`):** Literally solves static load paths on roofs, eaves, multi-storey timber frames, and arch bridges in ~10 microseconds — catching unsupported floating cantilevers (`FoS = 0.34 FAIL`) vs. properly braced `《营造法式》` column-beam-kingpost assemblies (`FoS = 1.56–3.22 PASS`). **Adopted in M68 as the Structural Load-Path Core of `city_arch_critic.rs`!**
   - **Post-Assembly BVH Spatial Overlap & Raycast Gate (`Exp 2C`, `13.7×–14.5×` speedup):** Builds in `0.24 ms` (`5K` parts) / `1.07 ms` (`20K` parts), executes overlap audits in `0.58–3.11 ms` (`14.5×` faster than brute force), and serves `4.67–13.22M` raycasts/sec on 1 Zen 5 core. Catches real post-assembly geometry/prop/wall/eave interpenetrations that scalar formula checks miss. **Adopted in M68 (`city_arch_critic.rs::SceneBvh`)!**
   - **Deterministic 6-DoF Offline Slope & Clutter Settling (`Exp 2A–2B`, `26–30 ms` one-time bake):** Slashes `24°` hillside prop clipping by **`-99.3%` (`178.7 → 1.3 mm`)** and eliminates **`100%` of prop-on-prop overlaps (`13 → 0`)** while producing organic slope-conforming boulders, market crates, and roadside vignettes on Huashan/Emei/Songshan/Dunhuang cliffs at **`0.000 ms` live runtime cost**.
2. **Tier P1/P2 — Live Interactive Gameplay & Marine Realism (`< 0.40 ms` Zen 5):**
   - **Continuous Capsule Move-and-Slide KCC + Dual-Foot Raycast IK (`Exp 3A`, `0.06 µs/char`):** Drives stair and `22°` mountain switchback foot-to-surface error from `89.1 mm` mean / `340 mm` max (`6` gait resets) down to **`0.000 mm` / `0` resets** — directly solving mountain stair climbs on Huashan `千尺幢`, Emei `九十九道拐`, and multi-storey inn staircases.
   - **8-Pontoon Archimedean Buoyancy (`Exp 3B`, `0.08 µs/boat`):** Replaces fixed sinusoidal bobbing (`sin(t)`) with genuine physical heel (`3.70°` peak → `1.88°` equilibrium list) and draft sink (`+5.24 cm`) when cargo or passengers board Quanzhou *Fuchuan* sea junks (`福船`), Qinghe canal sampans, or West Lake painted *Huafang* boats (`画舫`). **Adopted in M68 (`world_render.rs` maritime & canal buoyancy)!**
   - **Targeted AVBD Micro-Solver (SIGGRAPH 2025, `Exp 1A–1C`):** While TGS Soft (`Avian3D` / `Rapier3D`) hits a mass-ratio compliance ceiling at `100:1–1000:1` (`70–784 mm` sag, `160.9%` chain stretch), **AVBD** holds `1000:1` stacks to **`1.33 mm`** (`590×` tighter) and `400:1` 10-link hoist chains to **`1.68%` stretch / `0.58 mm` drop** (`30×–390×` tighter). Ideal for Quanzhou dockyard cargo cranes (`起货木吊`), Huashan iron climbing chains (`长空栈道铁索`), and hanging bronze censers/lanterns.
   - **Lazy "Wake-on-Contact" Tier-0 Destructible Prop Bubble (`Exp 5`, `<= 192` awake bodies):** Keeps `10,000` street/interior props dormant in static BVH proxies (`0.000 ms`) and hydrates only contacted/struck props during indoor/outdoor GTA-style wuxia combat. Runs **single-threaded** at **`0.044–0.051 ms` (`61.6×` faster than naive all-awake `3.144 ms`)** with **`100%` bit-exact deterministic replay** (Report 54 proved OS multithreading below `N ≈ 2,500` dynamic bodies is actually *slower* than 1 thread!).
3. **Tier P3 — Client-Visual Secondary Cloth Dynamics (`PostUpdate`, Zero Feedback into `jianghu_sim`):**
   - **Deterministic CPU XPBD/Verlet Cloth (`cloth_sim.rs`):** Zero-dependency `DynamicClothPatch` + `ClothCapsuleCollider` (5 XPBD constraint iterations: structural, shear, 2-hop bend, smooth double-sided normals, `< 4%` woven strain, `0` penetrations). Perfect for wind-flowing Song wine flags (`酒旗`), tavern/tea-shop silk banners (`幌子`), street-stall canopy valances, and character sashes/cloaks. **Adopted in M68 (`crates/jianghu_client/src/song_cloth.rs`)!**
   - **Future GPU Scaling (`Report 33` NeDO + OGC):** When scaling to dozens of multi-layered layered Song *hanfu* robes (`大袖衫 / 褙子 / 披帛`), follow Report 33's `Solidify(offset=+1.0)` & WGSL 4-pass roofline (`< 0.45 ms`) strictly one-way from skeleton capsules.
4. **Hard Anti-Leverage Guardrails (Non-Negotiable for Jianghu):**
   - **NEVER put `100K`–`20M` logical Song residents (`SimWorld` SoA, `SongSocietyState`, `desiring_living`) into a rigid-body physics engine.** Keep macro population pure deterministic fixed-point integer math (`0.239 ms` for `100K` agents, `0.080 ms` for `20M` macro residents).
   - **Zero Bevy/Physics-State Leakage:** `jianghu_core`, `jianghu_world`, and `jianghu_sim` MUST remain headless, scene-tree-free, pure Rust, and `100%` bit-exact deterministic (`StateHash` invariant). Tier P3 client cloth/buoyancy VFX read authoritative world state strictly one-way and NEVER mutate `SimWorld`.

---

## 2. Empirical Benchmark Reference Table (Distilled from Report 54)

| Subsystem / Solver | Legacy / Naive Baseline | Adopted Solver Upgrade | Measured Gain | Cost on Zen 5 | Jianghu Milestone |
| :--- | :--- | :--- | :--- | ---: | :---: |
| **Structural Load Path** | Scalar height/ratio check only | 2D/3D DSM Truss/Frame Solver | Catches unsupported eaves (`FoS 0.34 → 1.56`, `-97.2%` sag) | `1.4–15.2 µs` compile | **M68 (`city_arch_critic.rs`)** |
| **Post-Assembly Overlaps** | Brute-force `O(N²)` / unchecked | Pure-Rust `SceneBvh` AABB Tree | `13.7×–14.5×` speedup; `4.67–13.2M` rays/s; catches `100%` clips | `0.24–0.58 ms` compile | **M68 (`city_arch_critic.rs`)** |
| **Song Wine Flags & Silk** | Static rigid banner quads | Deterministic XPBD `DynamicClothPatch` | Realistic wind flutter, `< 4%` strain, `0` pole/body clips | `< 0.12 ms` client | **M68 (`song_cloth.rs`)** |
| **Harbor & Lake Boats** | Fixed `sin(t)` bobbing | Multi-Pontoon Archimedean Buoyancy | True wave pitch/roll, boarding heel & cargo draft | `0.08 µs/boat` client | **M68–M69 (Quanzhou & West Lake)** |
| **Hillside & Clutter PCG** | Flat `y = terrain(x,z)` AABB | Offline 6-DoF Rigid-Body Settling | `-99.3%` uphill burial (`178.7 → 1.3 mm`), `0` overlaps | `0.000 ms` live (`26 ms` bake) | **M69+ (Wave 1 cliffs & ruins)** |
| **Combat Debris & Hoists** | Static breakable swap / rigid rope | Lazy Wake Bubble (`<=192`) + AVBD Chains | `61.6×` faster than all-awake; `30×–390×` tighter chains | `0.05 ms` live (1T exact) | **M70+ (Combat destructibles & cranes)** |
| **Stair & Slope Foot-IK** | Tile height snapping | Capsule KCC + Dual-Foot BVH Raycast | `340 mm → 0.000 mm` foot error, `0` gait resets | `0.06 µs/char` live | **M70+ (Huashan/Emei/2F-3F stairs)** |

---

## 3. Concrete M68–M70 Engineering Integration Map

1. **M68 (`PR #217`) — Immediate Zero-Dependency Pure-Rust Physics Oracles & Live Cloth/Buoyancy:**
   - `rust/crates/jianghu_world/src/city_arch_critic.rs`:
     - Embedded pure-Rust **`SceneBvh`** (midpoint median-split AABB BVH with overlap pair queries & raycasts — zero new crate bloat, bit-exact, runs headless in `jianghu_world` and `DomainAuditM53` in `< 2 ms`).
     - Embedded pure-Rust **`DsmTrussSolver`** (2D/3D Direct Stiffness Method linear solver with Gaussian elimination + axial stress / Euler buckling / safety-factor checks for Song `《营造法式》` column-beam-eave cantilevers, multi-storey pagodas, and Rainbow Bridge arches).
   - `rust/crates/jianghu_client/src/song_cloth.rs`:
     - Deterministic Bevy `PostUpdate` **`SongClothPlugin`** (`DynamicClothPatch` + `ClothCapsuleCollider`, adapted directly from Survival-Lab's verified `cloth_sim.rs`) driving Qinghe wine flags, Bianjing street banners, Suzhou silk awnings, and Quanzhou harbor pennants — strictly Tier P3 one-way visual physics.
   - `rust/crates/jianghu_client/src/world_render.rs`:
     - Multi-pontoon deterministic **Archimedean Buoyancy** harmonic+hydrostatic solver (`buoyancy_pose`) on Quanzhou *Fuchuan* sea junks and Qinghe canal boats (and West Lake *Huafang* boats in M69!).
2. **M69 (`PR #218`) — Wave 1 Continent Regions (`Lin'an`, `Chengdu`, `Dunhuang`):**
   - Every Wave 1 region pack is audited automatically by `SceneBvh` + `DsmTrussSolver` + full City Planner & Architectural Critic (`Discipline #9`) before shipping, and offline slope grounding ensures zero hillside float/burial on Longjing tea hills and Mogao sandstone cliffs.
3. **M70+ — Live Tier-0 Capsule KCC, Wake-on-Contact Combat Destruction & AVBD Hoists:**
   - Unify `SceneBvh` across headless `jianghu_sim` combat LOS/knockback and client foot-IK; add targeted single-thread AVBD (`~400` LOC) for Quanzhou cargo cranes and Huashan `千尺幢` iron chains.
