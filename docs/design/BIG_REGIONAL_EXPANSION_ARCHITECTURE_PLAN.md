# M68–M71+ Big Regional Expansion Architecture & Preparation Plan (`万里江山 · 九州大观`)

- **Date**: 2026-12-13
- **Status**: Proposed Architecture & Multi-Stride Roadmap (Preparation: **M68**; Expansion Waves: **M69 → M71+**)
- **Baseline Inventory (Post-M66 `60477064`)**:
  - `13` playable regions packed inside the `±248 m` (`496 m × 496 m`) Qinghe Hero Hub (`HERO_HUB_HALF_M`)
  - `24 km × 24 km` continuous compressed Song Continent (`continent_pcg.rs`, `SONG_CONTINENT_HALF_M = 12,000 m`) with `24 m` Ring 0/1 procedural chunks + `96 m` Ring 2 & `384 m` Ring 3 SRTM clipmaps (`distant_lod.rs`)
  - `23` historical Yuanfeng-era Northern Song Circuits (*Lu* `路`) & `320` counties already modeled in `atlas.rs` (`2,822,400 km²`, `100K` SoA @ `0.239 ms/tick`, `20M` Empire @ `0.080 ms/tick`)

---

## 1. Why Preparation Must Precede Content Expansion (4 Hard Structural Bottlenecks)

Our M66 codebase audit exposed four critical scaling limits if we tried to add major new regions directly into the current layout:

| Bottleneck | Current State (Post-M66) | Failure Mode Without M68 Prep | M68 Architectural Solution |
|---|---|---|---|
| **1. `±248 m` Hub Exhaustion & Horizon Bleed** | All `13` regions sit packed inside `±248 m`; Shaolin mountain peaks already peek into Quanzhou Bay (`m66_10.png`) | Adding 6–8 macro-regions inside `±248 m` causes spatial collisions, mountain photobombing across flat lakes, and cramped travel | Place **all new macro-regions** out on the **`24 km × 24 km` continent (`±600 m .. ±10,500 m`)**, spaced **`1.4–5.5 km` apart** along real SRTM topography & post-roads (**zero horizon bleed!**) |
| **2. Monolithic Code Files** | `settlement.rs` = **`14,067` lines**; `sim.rs` = **`10,580` lines**; `world_render.rs` = **`7,157` lines** | Appending 8 regions pushes single files to `25K–40K` lines, crushing compile times and agent edit reliability | Split into modular **`regions/` packs** (`jianghu_world/src/regions/*`, `jianghu_client/src/regions/*`) behind a unified `RegionPackDescriptor` trait & registry |
| **3. Always-Resident GPU Entities** | `setup_scene` spawns ALL `13` regions' meshes/GLBs/lights permanently (`~19,000+` entities) | Spawning `21+` full regions permanently pushes entities past `55,000+`, inflating VRAM, shadow draw calls & startup barrier time | Tag every region's GPU entities with **`RegionEntityScope(RegionId)`** and stream **Active Region + Adjacent Overland Ring 0/1** (`<= 3` macro-regions resident; async spawn/despawn + zero-pop-in barrier!) |
| **4. Qinghe-Only Living Population** | `life_sim.rs` hardcodes `32` residents on `16` Qinghe `TownVenue`s | New cities/ports/grottoes become lifeless architectural dioramas instead of authentic living Song societies | Generalize to data-driven **`RegionVenueAnchor`** + **`RegionalLifeCohort`** (`16–32` culturally authentic live Tier-0 citizens per active macro-region, audited by **M67 Anthro/Ethic Critic**!) |

---

## 2. Target Scalable Multi-Region Architecture (M68 Preparation Foundation)

### 2.1 Modular `RegionPackDescriptor` Contract (`crates/jianghu_world/src/regions/`)
Extract `settlement.rs` cleanly without breaking a single existing coordinate, `ArchViz = 100.0/100`, or `StateHash`:
```rust
pub struct RegionPackDescriptor {
    pub id: WorldRegionId,
    pub code: &'static str,               // e.g. "region.liangzhe.linan_westlake"
    pub name_zh: &'static str,            // "临安西湖 · 苏堤烟柳"
    pub name_en: &'static str,            // "Lin'an West Lake · Su Causeway"
    pub circuit_id: u8,                   // Index into SONG_CIRCUITS[23]
    pub anchor_mm: (i32, i32),            // Continent center in mm (within ±11,500,000 mm)
    pub bounds_half_mm: (i32, i32),       // Footprint half-extents (e.g. 90_000 x 90_000 mm)
    pub base_elev_mm: i32,                // Welds seamlessly onto SRTM continent heightfield!
    pub climate_band: RegionalClimate,    // JiangnanHumid / ShuBasinMist / HexiArid / SteppeCold / TropicalPort
    pub cultural_archetype: CulturalArchetype, // UrbanMercantile / MonasticChan / MaritimeCosmopolis / SilkRoadOasis / FrontierGarrison
    pub music_theme: AudioThemeId,
    pub fog_profile: RegionFogSpec,
    pub specialty_skus: &'static [u16],   // Direct link to M48 6-Layer Item Ontology!
}
```
- **Clean Module Layout**:
  - `crates/jianghu_world/src/regions/mod.rs` — `RegionPackDescriptor`, `RegionVenueAnchor`, `VenueArchetype`, `RegionRegistry` (`region_at`, `nearest_region`, `wayposts`, `overland_corridors`).
  - `crates/jianghu_world/src/regions/core_hub.rs` — Existing Regions `0–12` preserved bit-exact (extracted gradually in safe zero-diff chunks so `ArchViz = 100.0`, `PlaytestM50`, `ExamM49`, and `DomainAuditM53` stay 100% green!).
  - `crates/jianghu_world/src/regions/exp_linan.rs`, `exp_chengdu.rs`, `exp_dunhuang.rs`, `exp_luoyang.rs`, `exp_yangzhou.rs`, `exp_yanyun.rs`, `exp_guangzhou.rs`, `exp_taishan.rs` — Self-contained 400–800 line packs!
- **Seamless Continent Terrain Weld**: Every macro-region outside `±248 m` registers as a first-class `HeroStampDef` in `continent_pcg.rs` with a smooth cosine-blended plateau transition (`plateau_radius_m` → `+36 m` skirt) directly onto `sample_continent_ground_height_mm`, so players can **either ride overland across the `24 km` continent OR fast-travel via `KeyM` / Post-Station (`驿站`)** with zero terrain seams!

### 2.2 GPU Active-Region Streaming & Precision Safety (`crates/jianghu_client/src/region_stream.rs`)
- **`RegionEntityScope(pub WorldRegionId)`**: Every regional building, prop, terrain platform, tree, water plane, PointLight, and FogVolume carries its `RegionEntityScope`.
- **Residency Policy (`MAX_RESIDENT_MACRO_REGIONS = 3`)**:
  - Core Qinghe Hub (`±248 m`) stays cached when player is within `600 m`; distant continent macro-regions (`>= 1.2 km` away) spawn on demand as player approaches `< 420 m` (or upon `KeyM` travel intent) and cleanly despawn beyond `> 680 m` (`LRU` eviction).
  - **Camera-Relative Floating Origin (Optional Safety Threshold)**: At `10 km` (`10,000.0 m`), IEEE-754 `f32` precision is `~0.00097 m` (`< 1 mm` — already sub-millimeter without origin shift!), and adding a clean `WorldOriginShift` resource if we ever push past `±16 km` guarantees zero vertex jitter even at `100+ km`.
- **Shared Weathered PBR & Modular Asset Budget**:
  - Reuse our existing **6 × `1024×1024` M63 KTX2 PBR triples**, `song_weathered_facade.wesl`, `song_wet_pavement.wesl`, `song_water.wesl`, and **12 M65 sculpted hero GLBs** across every new region!
  - Each new macro-region requires only **`4–6` signature architectural/landmark GLBs** baked via our parallel Blender 5.3.0 pipeline (`< 2.5 s` wall time, `< 1.5 MiB/GLB`), keeping total repo asset growth lean and `E:` disk headroom huge!

### 2.3 Regional Living Cohorts (`RegionalLifeCohort`) & Economy Coupling
- Generalize `life_sim.rs` from hardcoded Qinghe `TownVenue` to **`RegionVenueAnchor { archetype: VenueArchetype, x_mm, z_mm, y_mm, slots: [SlotOffset; 6] }`**:
  - `HomeQuarter`, `MorningMarket`, `Winehouse`, `TeaHouse`, `CraftWorkshop`, `MonasticHall`, `HarborPier`, `ApothecaryClinic`, `Academy`, `GuardPost`, `GranaryCharity` (`常平仓/居养院`), `Well`, `BridgeGate`.
- When the player enters ANY region (existing or expanded), `LivingWorldRoutineState` activates that region's **`16–32` named Tier-0 live citizens** with locally authentic:
  - **Occupations & Wardrobe** (Shaolin monks, Quanzhou *蕃商* spice brokers, Lin'an lake boatmen & tea pickers, Chengdu brocade weavers & `交子` bankers, Dunhuang Silk Road caravaneers & mural painters),
  - **Local Gastronomy & Supply Chain** (coupled directly to M48 `ontology_supply.rs` & M39 `trade_supply.rs` — buying Shu brocade in Chengdu and shipping via Yangtze/Grand Canal to Yangzhou/Lin'an/Quanzhou yields real regional price arbitrage!),
  - **Live M67 Anthropological, Ethical & Historical Audit** (`JSD` time-use, kinship commensality, monastic precepts, `常平仓` welfare floor, spatial dispersion, and inter-regional cultural divergence `JSD ≥ 0.12`!).

---

## 3. Master Continent Spatial Layout (`24 km × 24 km` — Zero Horizon Bleed!)

| Wave | Region ID & Name | Song Circuit (`atlas.rs`) | Continent Anchor `(x, z)` | Distance from Hub | Cultural & Gameplay Signature |
|---|---|---|---|---:|---|
| Existing (`0–12`) | Qinghe Hub + 12 Current Regions | `京东东路` + Core Hub | `(0 m, 0 m)` (`±248 m`) | `0 m` | Existing verified 13-region flagship core (100% preserved) |
| **Wave 1 (M69)** | **R14 · `临安西湖 · 苏堤烟柳`** | `两浙路` (12) | `(+1,850 m, +2,200 m)` | `2.87 km` | Su Causeway 6 arched stone bridges, Leifeng Pagoda, `三潭印月`, painted `画舫` pleasure boats, Longjing tea hills, scholar/boatman life |
| **Wave 1 (M69)** | **R15 · `成都锦官 · 望江竹市`** | `成都府路` (18) | `(-3,200 m, +1,650 m)` | `3.60 km` | Bamboo-grove teahouses, Shu Brocade (`蜀锦`) river-dyeing piers, Sichuan spice/pepper market, `交子务` world's first paper-currency exchange! |
| **Wave 1 (M69)** | **R16 · `河西敦煌 · 鸣沙石窟`** | `秦凤路` (9) | `(-4,800 m, -2,100 m)` | `5.24 km` | Painted sandstone cliff grottoes (`莫高窟`), Silk Road *caravanserai* (`胡商驿馆`), camel caravans, desert well water-rationing ethics |
| **Wave 2 (M70)** | **R17 · `洛阳龙门 · 伊水石窟`** | `京西北路` (3) | `(-1,450 m, -1,600 m)` | `2.16 km` | Limestone river grottoes, imperial peony gardens (`洛阳牡丹`), classical Neo-Confucian academy debates & Tianjin Bridge |
| **Wave 2 (M70)** | **R18 · `扬州二十四桥 · 漕运盐坊`** | `淮南东路` (10) | `(+2,100 m, +650 m)` | `2.20 km` | Northern Song **pound-lock (`复闸`)** Grand Canal engineering, Huainan salt-monopoly warehouses (`盐引`), moonlit 24-bridge promenade |
| **Wave 2 (M70)** | **R19 · `燕云雄关 · 居庸烽燧`** | `河北西路` (6) | `(-650 m, -3,900 m)` | `3.95 km` | Great Wall mountain pass, beacon-fire relay towers, Song-Liao `榷场` horse-tea border trading post, snow steppe patrol |
| **Wave 3 (M71)** | **R20 · `广州番坊 · 南海波斯市`** | `广南东路` (22) | `(+1,600 m, +4,600 m)` | `4.87 km` | Historical *Fanfang* international maritime quarter, Arab/Persian/Cantonese guild halls, lychee orchards & subtropical *qilou* arcades |
| **Wave 3 (M71)** | **R21 · `东岳泰山 · 十八盘南天门`** | `京东东路` (0) | `(+3,400 m, -1,500 m)` | `3.72 km` | Imperial `封禅` 18-bend mountain ascent (`0 → 44 m`), `南天门` stone portal, `玉皇顶` sunrise sea-of-clouds ordeal & sect duel |

*Every new macro-region is separated by **`>= 1.6 km`** of scenic overland Ring 0/1 countryside (post-roads, rural villages, wayside tea-sheds, ferries, hidden PCG tombs, and roaming trading coaches), eliminating horizon bleed completely while making overland horseback/carriage journeys genuinely atmospheric!*

---

## 4. Phased Stride Execution Plan (`M67 → M71`) & Strict Quality Gates

| Stride | Scope | Key Deliverables | Exit Gates (ALL Mandatory!) |
|---|---|---|---|
| **M67** | **Anthropological, Ethical & Historical Living-Character Critic + `life_sim.rs` Behavioral Realism Upgrade** | `anthro_ethic_critic.rs` (6 pillars), `VenueSlotRing` anti-crowding, household commensality & sick-care, `常平仓/居养院` welfare floor, monastic/seasonal precepts, Discipline #8 in `DomainAuditM53` & unified `frame_review_qa.py`, `ShowcaseM67` | `AnthroCriticM67` 6/6 PASS (`JSD ≤ 0.075`, crowding `< 4%`, `0` ethical/precept violations), `DomainAuditM53` `8/8 PASS`, unified `frame_review_qa.py --strict-gates` `PASS`, `Verify` 0 warnings |
| **M68** | **Big Regional Expansion Foundation (Refactor + Streaming + Regional Living Cohorts)** | `regions/` modular pack extraction (bit-exact Core Hub), `RegionEntityScope` GPU streaming (`<= 3` resident), `RegionVenueAnchor` + `RegionalLifeCohort` deployed across existing regions (Bianjing, Suzhou, Quanzhou, Shaolin!), `KeyM` 21-region interactive Song Atlas & continent road-graph links, `RegionalAssetKit` parallel Blender template | Zero regression on all 13 existing regions (`ArchViz = 100.0`, `PlaytestM50` 0 defects, `DomainAuditM53` 8/8, `100K` `p50 ≤ 0.28 ms/tick`), GPU entity count reduced by `>= 35%` via active-region streaming, live Tier-0 citizens verified in Bianjing/Suzhou/Quanzhou/Shaolin |
| **M69** | **Expansion Wave 1: Lin'an West Lake + Chengdu Brocade City + Dunhuang Silk Oasis (`13 → 16` Regions)** | 3 self-contained region packs, `~15` parallel Blender 5.3 signature GLBs (`Leifeng Pagoda`, `Su Causeway Arch`, `Shu Loom Pavilion`, `Jiaozi Exchange`, `Mogao Cliff Grottoes`, `Desert Caravanserai`), 3 culturally distinct `RegionalLifeCohort`s (`JSD ≥ 0.12` inter-regional divergence!), `Jiaozi` & Silk Road trade hooks, `ShowcaseM69` | Direct 1080p multi-pass pixel QA (`0` defects, `0` track anomalies, SOTA `>= 90 Grade A`), `ArchViz = 100.0`, `AnthroCritic` 6/6 PASS across all 16 regions, `PlaytestM50` expanded to 16 regions (`0` defects) |
| **M70** | **Expansion Wave 2: Luoyang Longmen + Yangzhou Grand Canal Locks + Yanyun Great Wall Pass (`16 → 19` Regions)** | 3 region packs, canal pound-lock mechanism (`复闸`), peony gardens, cliff grottoes, Song-Liao `榷场` border trade & frontier beacon events, `ShowcaseM70` | Same unified Visual + Domain + Anthro/Ethic `--strict-gates` `PASS` |
| **M71** | **Expansion Wave 3: Guangzhou *Fanfang* + Mt. Tai Imperial Ascent (`19 → 21` Regions) + Grand Continental Odyssey** | 2 region packs, 21-region seamless `KeyM` Song Empire tour, full 21-region autonomous playtest soak & final CRF-15 continental showcase | Full 21-region `PASS` across Visual SOTA, 8-Discipline Domain Expertise, 6-Pillar Anthro/Ethic Critic, 100K/20M Perf & Storage Discipline |
