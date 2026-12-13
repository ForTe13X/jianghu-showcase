# 行者江湖 · Jianghu (Public Showcase)

Public showcase repository for **Jianghu (行者江湖)**—a deterministic, real-time **Northern Song wuxia open-world action RPG and living-world sandbox** built in **Rust (`1.97.1`, edition `2024`)**, **Bevy (`0.20.1`, Vulkan)**, **Blender `5.3.0` + `BC7/Zstd` KTX2**, and **Zen 5 `AVX-512` (`VBMI` / `VNNI`) + `AVX2` / inline `asm!`**.

Roam **`11` playable Northern Song regions** across a **unified `24 km × 24 km` SRTM-grounded continent**—from Qinghe, Bianjing, Suzhou, Wudang, and Windcliff Peak Castle to **Mt. Huashan (`32 m`)** & **Mt. Emei (`36 m`)** with **Sacred Mountain Menpai Boss Sparring Trials (`风清玄 · 华山剑圣` & `灭绝静慧 · 峨眉宗师`)** and Quanzhou Maritime Silk Road architecture—backed by **6 consolidated real-world survey pillars (`100.0/100`)**, a **6-layer zero-bullwhip material & item ontology DAG**, **13-thinker deterministic autonomous living (`67.16M` resident-days/sec @ `16T`)**, an **AAA MMORPG HUD with live `[F11]` `中 / 中·EN / EN` i18n**, a **`117,000`-tick 7-persona autonomous playtester (`0` defects, `det=true`)**, and an **8-axis SOTA Visual Critic (`89.1/100` Grade `A`)**.

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu M40-M57 highlight reel: AAA MMORPG HUD & Feilong Zaitian twin orbiting dragons, refined Qinghe market & stone lions, live bilingual 3D Tianlong Babu paperdoll, real-SRTM Song Empire Atlas, and dusk Tianxia Wugou Spirit Dragon" width="820" />
</p>

<p align="center">
  <a href="#showcase">Showcase</a> ·
  <a href="#highlights">Highlights</a> ·
  <a href="#how-jianghu-differs-from-similar-projects">How It Differs</a> ·
  <a href="#verified-benchmarks">Benchmarks</a> ·
  <a href="#start-playing">Start Playing</a> ·
  <a href="#workspace--architecture">Workspace</a> ·
  <a href="#license">License</a>
</p>

> **Repository model:** Active day-to-day engine development lives in the private `ForTe13X/Jianghu` repository and is published here on `main` as clean, squashed showcase snapshots. Full-length **`1920×1080` Full HD @ `30 fps`** H.264 + `48 kHz` stereo audio captures are hosted as assets on GitHub Releases ([latest: `showcase-2026-12-13`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13)) to keep `git clone` fast and lean.

---

## Showcase

All loops below are direct, offscreen Vulkan captures rendered from the playable Rust/Bevy client (`0` runtime/shader/GLB/PNG errors, `0` lifetime-track anomalies, zero-pop-in PBR readiness barrier). **Full-length `1080p` HD videos with synthesized `48 kHz` stereo SFX & dynamic 4-theme Song modal BGM** are hosted across Releases:

- **Latest (`M41–M57`, `1920×1080 @ 30 fps`, [`showcase-2026-12-13`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13)):**
  [M44 Hero PBR Asset Refinement `32s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m44_asset_refinement.mp4) ·
  [M43 AAA MMORPG HUD & Live `[F11]` i18n `24s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m43_mmorpg_hud.mp4) ·
  [M42 16-Cohort Visual QA `32s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m42_multicohort_qa.mp4) ·
  [M41 7-Act Culinary Biopic `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m41_culinary_biopic.mp4) ·
  plus full-res `M45–M55` contact sheets (`m55`, `m52`, `m51`, `m49`, `m48`, `m47`, `m45`)
- **`M39–M40` (`1920×1080 @ 30 fps`, [`showcase-2026-12-12-m40`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12-m40)):**
  [M40 Unified 6-Pillar Real-World Surveys `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12-m40/jianghu_m40_unified_surveys.mp4) ·
  [M39 Deep Living Song Gastronomy & `67M+` ItemDna `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12-m40/jianghu_m39_living_gastronomy.mp4)
- **`M24–M38` (`1920×1080 @ 30 fps`, [`showcase-2026-12-12`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12)):**
  [M38 Continent & HM08 Cast `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m38_continent_characters.mp4) ·
  [M37 World-Engine Overhaul `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m37_world_engine.mp4) ·
  [M36 Open-Road Odyssey `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m36_open_road_odyssey.mp4) ·
  [M35 Continuous Odyssey `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m35_continuous_odyssey.mp4) ·
  [M34 PCG Tomb-City `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m34_dungeon_crawl.mp4) ·
  [M33 Warhorse & Azure Dragon `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m33_high_fidelity.mp4) ·
  [M32 Suzhou Living `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_suzhou_living_world.mp4) ·
  [M28–M31 Peak Fortress `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_peak_fortress_ultra.mp4) ·
  [M24–M27 Geology `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_realism_geology.mp4)
- **Archived (`M1–M23`, `1280×720 @ 30 fps`, [`showcase-2026-12-11`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11)):**
  [Menpai Citadel `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_menpai_citadel.mp4) ·
  [Qinggong & Bianjing `24s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_qinggong_world.mp4) ·
  [7-Day Odyssey `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_week_life.mp4) ·
  [Combat `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_m1_showcase.mp4) ·
  [100k Crowd LOD `5s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_m1_crowd_lod.mp4)

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m43-m44-mmorpg-hud-assets.gif" alt="M43-M44 AAA MMORPG HUD with trailing ghost boss health bar, illustrated Offering Deck, Feilong Zaitian twin dragons, Bianjing stone lions & carts, Wudang gilded braziers, bilingual 3D paperdoll, and dusk Emerald Spirit Dragon" width="100%" />
      <br />
      <strong>M43–M57 · AAA MMORPG HUD, Live <code>[F11]</code> i18n, Hero PBR &amp; Sacred Mountains</strong><br />
      Top-center MMORPG Boss Unit Frame with trailing ghost damage-ease bar, illustrated Offering Deck with vertical cooldown curtains &amp; <code>60×60</code> <code>绝学</code> orb, live <code>中 / 中·EN / EN</code> parity, refined Blender <code>5.3</code> hero Song PBR GLBs (<code>90.6–91.7/100</code>), plus <strong>Mt. Huashan (<code>32 m</code>)</strong> &amp; <strong>Mt. Emei (<code>36 m</code>)</strong> with Menpai Grandmaster Boss Trials (<code>M55–M57</code>).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m39-m40-gastronomy-surveys.gif" alt="M39-M40 Real-SRTM Northern Song Empire Atlas, Qinghe Winehouse banquet feast & Su Dongpo scroll, bustling Hongqiao takeout runners, calligraphic Zhouqiao Night Market, and Qilian USGS vertical ecology gorge" width="100%" />
      <br />
      <strong>M39–M40 · Real-World 6-Pillar Surveys, Song Gastronomy &amp; Calligraphic Streets</strong><br />
      Real satellite SRTM/ETOPO <em>Qianli Jiangshan</em> Empire Atlas (<code>15.89M</code> 1080 CE households, Kaifeng <code>74 m</code> / Chengdu <code>498 m</code>, <code>6/6 PASS 100/100</code>), <code>36</code>-dish Northern Song gastronomy, <code>14</code> calligraphic plaques/couplets/scrolls, <code>67M+</code> compositional <code>ItemDna</code>, and fluid non-puppet HM08 motion (<code>128</code>-frame VAT).
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m38-continent-hud.gif" alt="M38 unified 24 km Northern Song continent streaming, historical CC0 HM08 Song cast, live 3D Tianlong Babu x Tale of Wuxia Ink-Scroll Art Menu, and dusk Qinghe skyline" width="100%" />
      <br />
      <strong>M38 · 24 km Continent, Historical HM08 Cast &amp; 9-Tab Art Scroll</strong><br />
      Historically researched Northern Song HM08 cast (<code>交领右衽</code>, <code>褙子</code>, <code>襕衫</code>, <code>山文甲</code> lamellar cuirass, <code>512²</code> woven textiles, <code>1,311</code> GPU-VAT citizens), live <code>512×640</code> animated 3D Hero inside the 9-tab <em>Tianlong Babu</em> × <em>Tale of Wuxia</em> Art Scroll (<code>庖厨·珍馐</code>, <code>实测·志略</code>, <code>味圣·行纪</code>, live M45/M48 ontology &amp; living telemetry).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m37-world-engine.gif" alt="M37 world-engine overhaul: DepthPrepass Beer-Lambert refracted canal water, 3-tier Gusu Pavilion under Rayleigh cumulus clouds, Canglang river gorge with snow-capped Ring 2/3 clipmap mountains, and candlelit parallax dusk" width="100%" />
      <br />
      <strong>M37 · World-Engine Overhaul (Beer-Lambert Water, Sky &amp; Clipmaps)</strong><br />
      <code>DepthPrepass</code> Beer-Lambert refracted canal water (<code>song_water.wesl</code>), Simplex Hex-Tile + POM + 3D dipping strata terrain (<code>terrain_geo.wesl</code>), physical Rayleigh+Mie FBM cumulus sky dome, async Ring 2/3 distant terrain clipmaps (<code>324</code> cells over <code>24 km</code>), Two-Point ArchViz camera (<code>F10</code>), and candlelit parallax lattice windows.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m36-open-road.gif" alt="M36 uncut zero-teleport Northern Song open-road journey: Qinghe dawn departure, wayside tea-shed, lotus creek bridge with cranes and deer, F8 Tracker Sense, caravan ambush firestorm, and hidden crypt discovery" width="100%" />
      <br />
      <strong>M36 · 100% Uncut Northern Song Open-Road &amp; Stoneshard Loop</strong><br />
      Zero-teleport, zero-spin <code>185+ m</code> journey along the Imperial Post-Road with <code>3</code> rolling trading coaches, <code>18</code> road travelers, caravan ambush rescue, <code>F8</code> <code>望气寻踪</code> Tracker Sense, and <code>99.8/100</code> Open-World Audit (<code>90.9/100</code> photorealism).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m33-m34-chemistry-dungeon.gif" alt="M33-M34 Northern Song Warhorse gallop, 15-substance elemental chemistry lightning over ice, sculpted Mythic Azure Dragon volumetric storm, and seamless PCG underground tomb boss weakness burst and tiered loot pillars" width="100%" />
      <br />
      <strong>M33–M34 · Warhorse, 15-Substance Chemistry &amp; PCG Tomb-Cities</strong><br />
      Ridable Northern Song Warhorse (<code>照夜玉狮子</code>), live elemental chemistry chains (<code>LampOil → FireSea</code>, <code>Water → IceSheet → ElectrifiedWater</code>), sculpted Mythic Azure Dragon (record <strong><code>95.1/100</code></strong>, peak <code>99.1</code>), and zero-loading-screen descent into <code>5</code> repeatable 7-chamber PCG underground tomb-cities.
    </td>
  </tr>
</table>

<details>
<summary><strong>Latest full-resolution 1080p keyframe sheets (M55 Sacred Mountains, M52 Full Integration, M47 Couture, M44 Refinement &amp; M43 MMORPG HUD)</strong></summary>

<br />

![M55 Sacred Martial Mountains: Mt. Huashan 32 m Dragon Spine & Mt. Emei 36 m Golden Summit Sea of Clouds + Buddha's Glory (89.1/100 SOTA Visual Critic Grade A, 0 F/C frames, 0/720 track anomalies)](reports/bevy_showcase/m55_contact_sheet.jpg)

![M52 Full Integration: Zero-Pop-In PBR Barrier, Live M45 Autonomous Living & M48 6-Layer Ontology Telemetry in ZH/Bilingual/EN (91.6/100, 15/16 PASS, m52_00 = 97.1)](reports/bevy_showcase/m52_contact_sheet.jpg)

![M47 Diegetic Guofeng Couture & Tasteful Pop-Wuxia Enrichment (91.7/100, Detail 99.3, Neon 0.07%)](reports/bevy_showcase/m47_contact_sheet.jpg)

![M44 High-Fidelity Blender 5.3 Song Hero PBR Asset Refinement across 16 Cohorts (90.6/100, 14/16 PASS)](reports/bevy_showcase/m44_contact_sheet.jpg)

![M43 Comparative AAA MMORPG HUD Overhaul & Live F11 ZH / Bilingual / EN i18n Parity (89.8/100)](reports/bevy_showcase/m43_contact_sheet.jpg)

![M40 Unified 6-Pillar Real-World Survey Consolidation & Real-SRTM Northern Song Empire Atlas](reports/bevy_showcase/m40_contact_sheet.jpg)

![M39 Deep Living Song Gastronomy, Calligraphic Signage & Non-Puppet HM08 Motion](reports/bevy_showcase/m39_contact_sheet.jpg)

![M35 Museum-Grade CG Plate — Qinghe Northern Song Panorama](reports/bevy_showcase/cg/cg_qinghe_song_panorama.jpg)

</details>

<details>
<summary><strong>Earlier milestone loops (M1–M23: Menpai Citadel, 轻功 Rooftop Parkour, 7-Day Odyssey &amp; 100k Crowd LOD)</strong></summary>

<br />

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-menpai-citadel.gif" alt="M21-M23 Menpai skills and Stormveil-inspired vertical citadel" width="100%" />
      <br />
      <strong>Menpai Arsenal &amp; Peak Castle Acropolis</strong>
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-qinggong-world.gif" alt="M20 Qinggong rooftop parkour, Wudang Mountain, and Bianjing Fanlou" width="100%" />
      <br />
      <strong>轻功 Rooftop Parkour, 武当山 &amp; 汴京樊楼</strong>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-week-life.gif" alt="M15-M19 7-day Northern Song odyssey and 3-clue cases" width="100%" />
      <br />
      <strong>7-Day Living Song World &amp; 3-Clue Cases</strong>
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-combat-crowd.gif" alt="Offering Deck combat and 1,600 visible sculpted-robe NPCs" width="100%" />
      <br />
      <strong>Offering Deck Combat &amp; 100k Crowd LOD</strong>
    </td>
  </tr>
</table>

</details>

---

## Highlights

- **Sacred Martial Mountains, Menpai Boss Trials & Quanzhou Maritime Pipeline (`M53–M57`):**
  - Expanded playable Northern Song world to **`11` regions** by adding **Mt. Huashan (`西岳华山 · 苍龙剑脊`, `0 → 32.0 m`)** with fractured granite crags, `千尺幢`/`苍龙岭`, and cliff pines, and **Mt. Emei (`峨眉金顶 · 华藏云海与佛光`, `0 → 36.0 m`)** with backlit Sea of Clouds, concentric `峨眉佛光` optical glory rings, and gilded summit sanctuary—driven by a deterministic **Mountain-Climbing Ordeal Engine** (`mountain_ordeal.rs`).
  - **M57 Sacred Mountain Menpai Boss Trials (`mountain_trials.rs`)**: Pure fixed-point sparring trials atop both summits against **`风清玄 · 华山剑圣`** (`1,850 HP`, `520 Poise`, wind-aware aerial swordsmanship) and **`灭绝静慧 · 峨眉宗师`** (`1,920 HP`, `540 Poise`, golden-lotus radiance & frost sword arrays) with safe summit clamping, `+55%` aerial *Qinggong* counter bonuses, 3D grandmasters, and hero rim light.
  - **M56 Maritime Silk Road Asset Pipeline (`asset_pipeline_m56_maritime.py`)**: Parallel Blender `5.3` Quanzhou Port baker emitting `大宋福船` (3-mast ocean-going junk), `刺桐石塔` (5-storey granite harbor pagoda), `泉州市舶司` (swallowtail-eave customs hall), and `港埠吊机货垛` (dock crane & cargo).
  - **M53–M55 SOTA 8-Axis Visual Critic & 7-Discipline Domain Reality Check**: Automated `tools/sota_visual_critic.py` scoring **`89.1 / 100` (Grade `A`, `0` F/C frames)** alongside `jianghu_sim::domain_reality` passing **`7 / 7` disciplines (`97.84%`)**.
- **7-Persona Autonomous Playtester, 6-Layer Material Ontology & Parallel Autonomous Living (`M45–M52`):**
  - **M50/M55 Autonomous Long-Horizon Defect-Hunter (`playtester.rs`)**: `7` autonomous personas (`ExplorerParkourist`, `CombatMenpaiFuzzer`, `ArtisanGastronomeBiopic`, `SocialOutlawChaosMonkey`, `LongHorizonSoakBot`, `MountainPilgrimClimber`, `TombDungeonDelver`) running **`117,000` real 60 Hz ticks (`4,475 ticks/s`)** across all **`11/11` regions** (genuinely climbing Huashan `32 m` & Emei `36 m` summits and entering `6` PCG tombs) with **`0` defects** and bit-exact determinism (`det=true`)—having exposed and permanently fixed 5 real gameplay/world bugs.
  - **M48/M52 Northern Song 6-Layer Material & Item Ontology DAG (`ontology.rs`, `ontology_supply.rs`)**: `12` origin corridors → `24` raw materials → `10` artisan stations → `24` substrates → `48` finished supplies across `7` domains (`0` orphans, `0` bullwhip overshoots across 40d canal shocks), `5.69×` parallel Blender craft-station pipeline, zero-pop-in full-PBR readiness barrier (`m52_00 = 97.1/100`), and live telemetry surfaced in `KeyC` & `KeyM`.
  - **M45/M46 Deterministic Autonomous Living & Parallel Optimization (`desiring_living.rs`)**: 13-thinker Desiring-Function in a `200 B` zero-heap `Copy` POD running **`10,000 × 365d` (`3.65M` resident-days) at `60.3–67.16M rd/s` (`10.5×–11.1×` speedup @ 16T, bit-exact `1T == 16T`)**, paired with `M47` tasteful *Guofeng* couture (`91.7/100`, `0.07%` neon) and `M49` Lore & Biopic Narrative Exam (`8/8 PASS`).
- **AAA MMORPG HUD, Live `[F11]` i18n, 7-Act Culinary Biopic & 6-Pillar Real-World Surveys (`M39–M44`):**
  - **M43/M44 AAA MMORPG HUD & Hero PBR Refinement**: Top-center Boss Unit Frame with trailing ghost damage-ease bar, posture & telegraph cast bar, `104×104` bronze-mirror minimap + 5-slot buff tray, illustrated Offering Deck with cooldown curtains & `60×60` `绝学` medallion, *Qianli Jiangshan* 3D Hero Portrait backdrop, live `[F11]` `中 / 中·EN / EN` dual-tier typography (`NotoSerifSC` + `NotoSansSC-Medium`), and 6 beveled packed-PBR Song hero GLBs (`90.6/100`).
  - **M40/M41 Unified 6-Pillar Real-World Surveys & Culinary Biopic (`《味圣行纪》`)**: Real AWS Terrarium SRTM/ETOPO satellite DEM (`song_china_dem_256.bin`, max `5,530 m`, Kaifeng `74 m` / Chengdu `498 m`), 《元丰九域志》 1080 CE `15.89M`-household census, WorldClim/FAO HWSD soil, Peng Xinwei Yuanfeng wages (`158 文/日`) & rice (`76 文/斗`), 《平江图》/《营造法式》 `1 宋尺 = 312 mm`, USGS Spectral v7 + Flora of China (`6/6 PASS 100.0/100`), plus Bergson–Spinoza 7-Act Culinary Biopic (`9th` Art-Scroll tab `味圣·行纪`).
  - **M39 Deep Living Gastronomy & Non-Puppet HM08 Motion**: `32` kinship-bound live citizens (`8` households), `36`-dish Song gastronomy, `14` calligraphic indoor/outdoor plaques/scrolls/menu boards, `67M+` compositional `ItemDna` (`1.07B` engraved), full-rate `export_frame_step=1` HM08 GLBs, and `128`-frame HM08 GPU-VAT (`1,311` live citizens in `3` batches).
- **World-Engine Overhaul, 10 Menpai Skills, 15-Substance Chemistry & Zen 5 Frontier Kernels (`M20–M38`):**
  - `DepthPrepass` Beer-Lambert refracted water, Simplex Hex-Tile + POM + 3D dipping strata terrain, Rayleigh+Mie cumulus sky dome, async Ring 2/3 clipmaps (`24 km`), `10` articulated 3D Menpai skills, `15`-substance elemental chemistry, ridable Warhorse (`照夜玉狮子`), `4` `轻功` styles + `轻功破窗` cutaway breaches, `5` repeatable 7-chamber PCG underground tomb-cities, and bit-exact `AVX-512 VBMI`/`VNNI`, `HashedTimingWheel`, Lisp-AOT, and `20M`-resident empire CSR kernels.

---

## How Jianghu Differs from Similar Projects

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia Action RPGs *(e.g. Where Winds Meet, Black Myth)* | Indie Wuxia Sandboxes *(e.g. Hero's Adventure, Taiwu Scroll)* | Soulslike Action RPGs *(e.g. Elden Ring)* | Retro Wuxia MMORPGs *(e.g. TLBB 天龙八部, JX3 剑网3)* |
| --- | --- | --- | --- | --- | --- |
| **Real-World Survey & Ontology** | **6 consolidated empirical pillars** (real SRTM DEM, 1080 CE `15.89M`-hh census, WorldClim/FAO, 《营造法式》) + **6-layer zero-bullwhip material ontology** | Stylized fantasy-historical landscapes | Fictionalized or stylized historical stats | Pure dark-fantasy geography | Stylized zones & inflated MMO currency |
| **World Scale & Verticality** | **`11` regions incl. Mt. Huashan (`32 m`) & Mt. Emei (`36 m`) + `24 km` continent + `5` PCG tombs + `100k` SoA / `20M` Empire** | Large curated 3D maps; low dynamic population | Node-graph overworld maps | Handcrafted interconnected world | Sharded server zones |
| **Combat, HUD & Living World** | **AAA MMORPG HUD (`[F11]` `ZH/EN`) + *Soul Sacrifice* / *Elden Ring* combat + `10` Menpai skills + Summit Boss Trials + `15`-substance chemistry + `36`-dish Song gastronomy** | Third-person parry/combo combat; scripted hubs | Turn-based or 2D combat; strong sect text sim | Stamina-gated melee & spells; minimal civil life | Tab-target hotbars & auction house loops |
| **Verification & Frontier Perf** | **Pure Rust + Bevy, `117K`-tick 7-persona autonomous playtester (`0` defects), 8-axis SOTA Visual Critic (`Grade A`), `67.16M rd/s` parallel living, `AVX-512` / Lisp-AOT** | Proprietary UE5/C++; manual QA | Unity/C#; limited headless replay | Proprietary C++; non-deterministic | Closed server/client MMOs with P2W |
| **Monetization & Runtime** | **100% local offline native binary, zero P2W, zero cloud dependencies, source-available showcase** | Commercial / live-service F2P | Commercial single-player | Commercial single-player | Live-service F2P / subscription |

---

## Verified Benchmarks

Measured from `tools/bevy_dev.ps1` (`Verify`, `BenchM46`, `BenchM38`, `ExamM49`, `PlaytestM50`, `DomainAuditM53`, `ShowcaseM55`) on AMD Ryzen AI MAX+ 395 (Zen 5 `AVX-512F/BW/VBMI/VNNI`) + RTX 4090:

| Subsystem / Gate | Verified Frontier Result | Baseline / Budget | Status / Headroom |
| --- | --- | --- | --- |
| **Workspace Verification (`Verify`)** | **`71 / 71` Rust unit tests PASS** (`13 core + 48 sim + 10 world`), **`0` clippy warnings** (`-D warnings`) | All targets | **PASS** |
| **7-Persona Autonomous Playtester (`PlaytestM50`)** | **`117,000` real 60 Hz ticks (`4,475 ticks/s`)**, `11/11` regions, both `32 m`/`36 m` summits climbed, `6` PCG tombs | **`0` defects** | **PASS (`det=true`)** |
| **7-Discipline Domain Reality Check (`DomainAuditM53`)** | **`7 / 7 PASS` (`97.84%` in `89.9 ms`)** (Geomorph `98.2%`, Arch `98.0%`, Econ `98.5%`, Mountain `97.2%`, Combat `96.8%`, Culture `98.0%`, Pareto `98.2%`) | `6/6` M40 surveys `100%` | **PASS** |
| **SOTA 8-Axis Visual Critic & Frame QA (`ShowcaseM55` / `M52`)** | **`89.1 / 100` Grade `A`** (`0` F/C frames, `Depth 90.7`, `Craft 93.8`, `HUD 99.7`) · `M52` **`91.6/100`** (`15/16` PASS) · Peak **`95.1/100`** (`M33`) | `0` runtime/shader errors | `0` track anomalies |
| **Parallel Autonomous Living Cohort (`BenchM46`, `10K × 365d`)** | **`60.30–67.16M` resident-days/sec** (`10.50×–11.11×` @ 16T, `200 B` zero-heap POD, `0` violations) | `1T` scalar baseline | **Bit-exact (`1T==16T`)** |
| **`100,000`-Agent `SimWorld` Tiered 60 Hz Step** | **`p50 = 0.205–0.215 ms/tick`** · **`7.06 MiB`** (`74.0 B/agent`, zero RAM bloat) | `16.67 ms` @ 60 Hz | **`98.7%` headroom** |
| **Compact Song Empire SoA + CSR (`20,000,000` residents)** | **`0.074–0.084 ms/tick`** · **`610.4 MiB`** (`32 B/resident`, `23` Song circuits) | `16.67 ms` @ 60 Hz | **`99.5%` headroom** |
| **Zen 5 Frontier Kernels (`BenchM38` / `BenchM46`)** | `TimingWheel` **`42–60×`** · `AVX-512 VBMI` **`22–28×`** · `Lisp-AOT` **`12.0–12.3×`** · `AVX-512 VNNI` **`9.5–10.4×`** · `AVX2 AoE` **`3.8–4.5×`** | Scalar / Heap / VM | **Bit-exact** |
| **M49 Lore & Biopic Life Exam (`ExamM49`)** | **`8 / 8 PASS`** (`197 ms`, `61,440` resident-days `0` violations, `0` bullwhip overshoots) | `8` invariants | **PASS** |

---

## Start Playing

### Prerequisites (Windows)

- [Rust with rustup](https://rustup.rs/) (pinned by `rust/rust-toolchain.toml` to **`1.97.1`**)
- Visual Studio C++ Build Tools with a Windows SDK
- Vulkan-capable GPU (discrete or integrated)
- Optional: `ffmpeg` and Python 3 (Pillow/NumPy) on `PATH` to record `1080p` showcases or run `sota_visual_critic.py` / `frame_review_qa.py`

### Launch & Verification Commands

```powershell
# Build and launch the interactive Bevy 0.20 3D client (release mode)
./tools/bevy_dev.ps1 -Action Play -Release

# Run full workspace verification (fmt + 71/71 release tests + clippy -D warnings)
./tools/bevy_dev.ps1 -Action Verify -Release

# Run parallel autonomous living + 100K/20M performance benchmarks
./tools/bevy_dev.ps1 -Action BenchM46

# Run the 117,000-tick 7-persona autonomous playtester & 7-discipline domain audit
./tools/bevy_dev.ps1 -Action PlaytestM50
./tools/bevy_dev.ps1 -Action DomainAuditM53

# Or invoke Cargo directly from rust/
cd rust
cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000
```

### Controls

| Action | Keyboard / Mouse | Controller |
| --- | --- | --- |
| Move / Strafe / Camera Rotate | **W A S D** | **Left Stick** · **Right Stick** |
| Light Attack / Heavy Slash / 3-Page Offering Cast | **LMB / J** · **RMB / K** · **1 / 2 / 3** | **X / Y / B** · **Hold LB/RB + X/Y/B** · **RT** Charge |
| **Menpai Signature Skills** (`10` skills + Summit Trials) | **4 – 9** · **P** (cycle Menpai) | **LB + RB** Ultimate · **D-Pad ↑/←/→/↓** Cross-HUD |
| **`轻功` Cloud Leap / Rooftop Parkour / Mid-Air `轻功破窗`** | **Space** (multi-jump in air) | **A** |
| Mount / Dismount Northern Song Warhorse (`照夜玉狮子`) | **R** | **L3** |
| Context Interact (Gather, Cook, Inn, Clues, Levers, Chests, Crypts, Post-Station) | **V** / **E** | **A / Context** |
| Open 9-Tab **Ink-Scroll Art Menu** (`侠客行卷`, `庖厨·珍馐`, `实测·志略`, `味圣·行纪`) | **C** | **Start** · **LB/RB** switch tabs · **RS** rotate 3D Hero |
| Real-SRTM Artistic Song Cartographic Worldview (`舆图大观`) | **M** | **Select / Back** |
| Tracker Sense (`望气寻踪`) / ArchViz Camera / Live i18n (`中 / 中·EN / EN`) | **F8** · **F10** · **F11** | — |
| Quick Post-Station Region Travel / Save & Load Multi-Slot JSON | **N** · **F5 / F9** | — |

---

## Workspace & Architecture

```text
rust/
├── Cargo.toml                 # 5-crate Rust 2024 workspace (Rust 1.97.1, Bevy 0.20.1)
├── crates/
│   ├── jianghu_core/          # Deterministic primitives, 67M+ ItemDna, 6-layer Ontology DAG, biopic ontology, 6-pillar survey data & i18n
│   ├── jianghu_world/         # Real SRTM DEM, 24 km continent PCG, 11 regions (incl. Huashan 32m & Emei 36m), SpatialGraph & 5 PCG tombs
│   ├── jianghu_sim/           # 100k SoA, 20M Empire CSR, desiring_living (67M rd/s), mountain_ordeal/trials, playtester, domain_reality, ontology_supply, gastronomy, AVX-512/Lisp-AOT
│   ├── jianghu_client/        # Bevy 0.20.1 Vulkan renderer, WESL shaders, 128f GPU-VAT, AAA MMORPG HUD, 9-tab live 3D Art Scroll, SFX/BGM & recorder
│   └── jianghu_bench/         # Headless BenchM38/M46, ExamM49, PlaytestM50 & DomainAuditM53 runner
├── assets/                    # HM08 GLBs, 128f VAT, M39 culinary/signage, M40 SRTM DEM, M44–M56 hero/couture/ontology/mountain/maritime GLBs & BC7 KTX2
└── data/                      # Canonical skills, tiles, items & homoiconic song_rules.lisp
tools/
├── bevy_dev.ps1               # Portable build, verify, BenchM38/M46, ExamM49, PlaytestM50, DomainAuditM53, CriticM53 & M1–M55 1080p showcase runner
├── sota_visual_critic.py      # 8-axis SOTA-Frontier automated visual critic (Grade S/A/B/C/F + Pareto remediation queue)
├── asset_pipeline_m48.py / m54_mountains.py / m56_maritime.py  # Parallel Blender 5.3.0 PBR asset pipelines with budget validation
├── survey_ingest/consolidate_real_surveys.py                   # 6-pillar real-world SRTM/census/climate/price/architecture/USGS ingestor
└── frame_review_qa.py         # Automated photorealism, naturalism & lifetime-track frame reviewer
reports/bevy_showcase/         # M1–M55 QA_REPORT.md, audits, SOTA critic reports, contact sheets & CG plates
```

Further documentation:
[QA & Benchmark Report](reports/bevy_showcase/QA_REPORT.md) ·
[M55 Sacred Mountains & Critic Audit](reports/bevy_showcase/M55_SACRED_MOUNTAINS_AND_CRITIC_AUDIT.md) ·
[M52 Full Integration Audit](reports/bevy_showcase/M52_ONTOLOGY_UI_AND_FINAL_QA_AUDIT.md) ·
[M50 Autonomous Playtester Audit](reports/bevy_showcase/M50_AUTONOMOUS_PLAYTEST_AUDIT.md) ·
[M46 Perf Optimization Audit](reports/bevy_showcase/M46_PERF_OPTIMIZATION_AUDIT.md) ·
[M40 Real-World Survey Audit (`6/6 PASS`)](reports/bevy_showcase/M40_UNIFIED_SURVEYS_AUDIT.md) ·
[M39 Living Gastronomy Audit](reports/bevy_showcase/M39_LIVING_GASTRONOMY_AUDIT.md) ·
[Engine ADR (`Bevy + Rust + ASM`)](docs/adr/0013-engine-bevy-rust-asm.md)

---

## Development & Verification

```powershell
# Format check, release unit tests (71/71), and warning-denying Clippy
./tools/bevy_dev.ps1 -Action Verify -Release

# Run full automated QA & performance gate suite
./tools/bevy_dev.ps1 -Action BenchM46
./tools/bevy_dev.ps1 -Action ExamM49
./tools/bevy_dev.ps1 -Action PlaytestM50
./tools/bevy_dev.ps1 -Action DomainAuditM53

# Re-record latest offscreen 1080p Vulkan showcase captures & SOTA Visual Critic reports
./tools/bevy_dev.ps1 -Action ShowcaseM55
./tools/bevy_dev.ps1 -Action ShowcaseM52
./tools/bevy_dev.ps1 -Action ShowcaseM44
./tools/bevy_dev.ps1 -Action ShowcaseM43
```

---

## License

Copyright © 2026 Yang Peng (ForTe13X) — **All rights reserved** (source-available public showcase for personal evaluation and study). See [LICENSE](LICENSE) for full terms and third-party crate/asset exceptions.
