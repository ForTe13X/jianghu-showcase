# 行者江湖 · Jianghu (Public Showcase)

Public showcase repository for **Jianghu (行者江湖)**—a deterministic, real-time **Northern Song wuxia open-world action RPG and living-world sandbox** built in **Rust (`1.97.1`, edition `2024`)**, **Bevy (`0.20.1`, Vulkan)**, **Blender `5.3.0` + `BC7/Zstd` KTX2**, and **Zen 5 `AVX-512` (`VBMI` / `VNNI`) + `AVX2` / inline `asm!`**.

Roam a **unified `24 km × 24 km` streamed Northern Song continent** grounded in **6 consolidated real-world & historical survey pillars** (real AWS SRTM/ETOPO satellite DEM + D8 hydrology, 《元丰九域志》 1080 CE `15.89M`-household census, WorldClim + FAO HWSD soil, Peng Xinwei Yuanfeng wage/price tables, 《平江图》 / 《营造法式》 `1 宋尺 = 312 mm`, and USGS Spectral Library + Flora of China), live alongside **32 kinship-bound Song citizens** with full-rate non-puppet HM08 motion, **`36`-dish Northern Song gastronomy**, **`67M+` compositional Wuxia equipment `ItemDna` (`1.07B` engraved)** across a **4-corridor Silk Road / Grand Canal supply chain**, a ***Tianlong Babu* (`天龙八部`) × *Tale of Wuxia* (`侠客风云传前传`) 8-tab Ink-Scroll Art Menu with a live 3D rotating Hero**, **15-substance elemental chemistry**, **10 Menpai martial arts**, **5 PCG underground tomb-cities**, and deterministic empire simulation scaling to **`20,000,000` residents in `610.4 MiB` at `0.074–0.084 ms/tick`**.

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu M33-M40 in-engine highlight reel: Real-SRTM Northern Song Empire Atlas, smooth non-puppet Hongqiao Bridge citizens & calligraphic signage, live 3D Tianlong Babu paperdoll, golden-dusk Spirit Dragons, and sculpted Mythic Azure Dragon storm" width="820" />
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

> **Repository model:** Active day-to-day engine development lives in the private `ForTe13X/Jianghu` repository and is published here on `main` as clean, squashed showcase snapshots. Full-length **`1920×1080` Full HD @ `30 fps`** H.264 + `48 kHz` stereo audio captures are hosted as assets on GitHub Releases ([latest: `showcase-2026-12-12-m40`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12-m40)) to keep `git clone` fast and lean.

---

## Showcase

All loops below are direct, offscreen Vulkan captures rendered from the playable Rust/Bevy client (`0` runtime/shader/GLB/PNG errors, `0` lifetime-track anomalies). **Full-length `1080p` HD videos with synthesized `48 kHz` stereo SFX & dynamic 4-theme Song modal BGM** are hosted across Releases:

- **Latest (`M39–M40`, `1920×1080 @ 30 fps`, [`showcase-2026-12-12-m40`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12-m40)):**
  [M40 Unified 6-Pillar Real-World Surveys & SRTM Empire Atlas `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12-m40/jianghu_m40_unified_surveys.mp4) ·
  [M39 Deep Living Song Gastronomy, 67M+ ItemDna & Non-Puppet HM08 Motion `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12-m40/jianghu_m39_living_gastronomy.mp4)
- **`M24–M38` (`1920×1080 @ 30 fps`, [`showcase-2026-12-12`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12)):**
  [M38 Continent, HM08 Cast & TLBB HUD `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m38_continent_characters.mp4) ·
  [M37 World-Engine Overhaul `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m37_world_engine.mp4) ·
  [M36 Uncut Open-Road & Stoneshard Loop `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m36_open_road_odyssey.mp4) ·
  [M35 Zero-Teleport Continuous Odyssey `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m35_continuous_odyssey.mp4) ·
  [M34 PCG Underground Tomb-City `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m34_dungeon_crawl.mp4) ·
  [M33 Warhorse, Chemistry & Azure Dragon `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_m33_high_fidelity.mp4) ·
  [M32 Suzhou Living World `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_suzhou_living_world.mp4) ·
  [M28–M31 Peak Fortress Ultra `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_peak_fortress_ultra.mp4) ·
  [M24–M27 Realism & Geomorphology `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12/jianghu_realism_geology.mp4)
- **Archived (`M1–M23`, `1280×720 @ 30 fps`, [`showcase-2026-12-11`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11)):**
  [Menpai Skills & Citadel `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_menpai_citadel.mp4) ·
  [Qinggong, Wudang & Bianjing `24s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_qinggong_world.mp4) ·
  [7-Day Multi-Region Odyssey `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_week_life.mp4) ·
  [Combat & Strongholds `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_m1_showcase.mp4) ·
  [100k World / 1,600 Crowd LOD `5s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_m1_crowd_lod.mp4)

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m39-m40-gastronomy-surveys.gif" alt="M39-M40 Real-SRTM Northern Song Empire Atlas, Qinghe Winehouse banquet feast & Su Dongpo scroll, bustling Hongqiao takeout runners, calligraphic Zhouqiao Night Market, and Qilian USGS vertical ecology gorge" width="100%" />
      <br />
      <strong>M39–M40 · Real-World 6-Pillar Surveys, Song Gastronomy &amp; Calligraphic Streets</strong><br />
      Real satellite SRTM/ETOPO <em>Qianli Jiangshan</em> Empire Atlas (<code>15.89M</code> 1080 CE households, Kaifeng <code>74 m</code> / Chengdu <code>498 m</code>, <code>6/6 PASS 100/100</code>), <code>36</code>-dish Northern Song gastronomy (<code>蟹酿橙</code>, <code>东坡焖肉</code>, <code>七汤点茶</code>, <code>州桥夜市</code>), <code>14</code> calligraphic plaques/couplets/scrolls, <code>67M+</code> compositional <code>ItemDna</code>, and fluid non-puppet HM08 motion (<code>128</code>-frame VAT).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m38-continent-hud.gif" alt="M38 unified 24 km Northern Song continent streaming, historical CC0 HM08 Song cast, live 3D Tianlong Babu x Tale of Wuxia Ink-Scroll Art Menu, and dusk Qinghe skyline" width="100%" />
      <br />
      <strong>M38 · 24 km Continent, Historical HM08 Cast &amp; TLBB × Wuxia HUD</strong><br />
      Historically researched Northern Song HM08 cast (<code>交领右衽</code>, <code>褙子</code>, <code>襕衫</code>, <code>山文甲</code> lamellar cuirass, <code>512²</code> woven textiles, <code>1,311</code> GPU-VAT citizens), live <code>512×640</code> animated 3D Hero inside the 8-slot <em>Tianlong Babu</em> paperdoll + 8-tab Ink-Scroll Art Menu (<code>庖厨·珍馐</code>, <code>实测·志略</code>) and seamless horseback streaming across <code>13</code> Hero Stamps (<code>89.9/100</code>).
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m37-world-engine.gif" alt="M37 world-engine overhaul: DepthPrepass Beer-Lambert refracted canal water, 3-tier Gusu Pavilion under Rayleigh cumulus clouds, Canglang river gorge with snow-capped Ring 2/3 clipmap mountains, and candlelit parallax dusk" width="100%" />
      <br />
      <strong>M37 · World-Engine Overhaul (Beer-Lambert Water, Sky &amp; Clipmaps)</strong><br />
      <code>DepthPrepass</code> Beer-Lambert refracted canal water (<code>song_water.wesl</code>), Simplex Hex-Tile + POM + 3D dipping strata terrain (<code>terrain_geo.wesl</code>), physical Rayleigh+Mie FBM cumulus sky dome, async Ring 2/3 distant terrain clipmaps (<code>324</code> cells over <code>24 km</code>), Two-Point Eye-Level ArchViz camera (<code>F10</code>), and candlelit box-projected parallax lattice windows (<code>song_lattice_window.wesl</code>).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m36-open-road.gif" alt="M36 uncut zero-teleport Northern Song open-road journey: Qinghe dawn departure, wayside tea-shed, lotus creek bridge with cranes and deer, F8 Tracker Sense, caravan ambush firestorm, and hidden crypt discovery" width="100%" />
      <br />
      <strong>M36 · 100% Uncut Northern Song Open-Road &amp; Stoneshard Loop</strong><br />
      Zero-teleport, zero-spin <code>185+ m</code> journey along the Imperial Post-Road (<code>清河虹桥 → 杏花桑麻村 → 十里长亭·官道茶棚 → 翠溪石桥 → 姑苏桃花坞 → hidden crypt</code>) with <code>3</code> rolling trading coaches, <code>18</code> road travelers, caravan ambush rescue, <code>F8</code> <code>望气寻踪</code> Tracker Sense, and <code>99.8/100</code> Open-World Audit (<code>90.9/100</code> photorealism).
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m33-m34-chemistry-dungeon.gif" alt="M33-M34 Northern Song Warhorse gallop, 15-substance elemental chemistry lightning over ice, sculpted Mythic Azure Dragon volumetric storm, and seamless PCG underground tomb boss weakness burst and tiered loot pillars" width="100%" />
      <br />
      <strong>M33–M34 · Warhorse, 15-Substance Chemistry &amp; PCG Tomb-Cities</strong><br />
      Ridable Northern Song Warhorse (<code>照夜玉狮子</code>), live elemental chemistry chains (<code>LampOil → FireSea</code>, <code>Water → IceSheet → ElectrifiedWater</code>), sculpted Mythic Azure Dragon <code>苍龙破九霄</code> (record <strong><code>95.1/100</code></strong>, peak <code>99.1</code>), and zero-loading-screen descent into <code>5</code> repeatable 7-chamber PCG underground tomb-cities with weakness bosses &amp; <code>T1–T5</code> loot pillars.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-menpai-citadel.gif" alt="M21-M23 Menpai skills and Stormveil-inspired vertical citadel: Feilong Zaitian twin orbiting dragons, 2F keep window breach, 16m Zhongchong Jian Qi bazooka beam, and Big Dipper Celestial Guardian" width="100%" />
      <br />
      <strong>Menpai Arsenal &amp; Stormveil-Grade Peak Castle Acropolis</strong><br />
      Multi-route vertical fortress (<code>听风悬城 · 凌霄绝顶 · 镇岳天堡</code>, <code>0 → 22.4 m</code>) with shortcut winch levers, 3-storey cutaway Inner Keep &amp; Imperial Throne Hall, <code>飞龙在天</code> orbiting dragon sentries, <code>中冲剑 · 破军重炮</code> <code>16 m</code> Qi railgun, and <code>北斗神兽天象阵</code> Big Dipper Celestial Guardian.
    </td>
  </tr>
</table>

<details>
<summary><strong>Earlier milestone loops (M1–M20: 轻功 Rooftop Parkour, 7-Day Multi-Region Odyssey &amp; 100k Crowd LOD)</strong></summary>

<br />

<table>
  <tr>
    <td width="33%" valign="top">
      <img src="docs/media/showcase-qinggong-world.gif" alt="M20 Qinggong rooftop parkour, 2F window breach into cutaway winehouse, Wudang Mountain cliffs and waterfalls, and Bianjing Fanlou imperial avenue" width="100%" />
      <br />
      <strong>轻功 Rooftop Parkour, 武当山 &amp; 汴京樊楼</strong><br />
      4 trait-driven <code>轻功</code> styles, mid-air <code>轻功破窗</code> window breaches into 2F/3F cutaways, Wudang cliffs &amp; waterfalls, and Bianjing sky-bridge.
    </td>
    <td width="33%" valign="top">
      <img src="docs/media/showcase-week-life.gif" alt="M15-M19 7-day Northern Song odyssey: South Fishery canal barges, 3-storey Qixia Academy case investigation, Heifeng Labyrinth lever/portcullis vault, and lantern-lit Hongqiao night market" width="100%" />
      <br />
      <strong>7-Day Living Song World &amp; 3-Clue Cases</strong><br />
      Foraging, cooking, 2F inn lodging, arbitrage trade, <code>4★–6★</code> ore forging, solvable 3-clue cases, and lever/portcullis labyrinths.
    </td>
    <td width="33%" valign="top">
      <img src="docs/media/showcase-combat-crowd.gif" alt="Real-time Offering Deck combat on Hongqiao bridge, indoor cutaway brawl with prop destruction, celestial sword-rain, and 1,600 simultaneous visible sculpted-robe NPCs" width="100%" />
      <br />
      <strong>Offering Deck Combat &amp; 100k Crowd LOD</strong><br />
      Indoor/outdoor Offering Deck combat with prop destruction and <code>1,600</code> visible sculpted-robe NPCs from a <code>100k</code> SoA world.
    </td>
  </tr>
</table>

</details>

<details>
<summary><strong>Full-resolution keyframe contact sheets &amp; CG art plates (M24–M40 + M1–M23)</strong></summary>

<br />

![M40 Unified 6-Pillar Real-World Survey Consolidation & Real-SRTM Northern Song Empire Atlas — 16 Full HD keyframes](reports/bevy_showcase/m40_contact_sheet.jpg)

![M39 Deep Living Song Routine, Non-Puppet HM08 Animation, 67M+ ItemDna, Song Gastronomy & Calligraphic Signage — 16 Full HD keyframes](reports/bevy_showcase/m39_contact_sheet.jpg)

![M38 Unified 24 km Song Continent, Historical HM08 Cast & TLBB × Tale of Wuxia Controller HUD — 16 Full HD keyframes](reports/bevy_showcase/m38_contact_sheet.jpg)

![M37 Full World-Engine Overhaul: Beer-Lambert Water, POM Strata, Rayleigh Cumulus Sky, Ring 2/3 Clipmaps & GPU-VAT — 16 Full HD keyframes](reports/bevy_showcase/m37_contact_sheet.jpg)

![M36 100% Uncut Northern Song Open-Road World & Stoneshard Loop — 16 Full HD keyframes](reports/bevy_showcase/m36_contact_sheet.jpg)

![M33 Warhorse, Wildlife, 15-Substance Elemental Chemistry & Sculpted Mythic Azure Dragon (95.1/100 Record) — 16 Full HD keyframes](reports/bevy_showcase/fidelity_contact_sheet.jpg)

![M34 Seamless PCG Underground Tomb-Cities, Multi-Phase Weakness Boss & Tiered Loot Pillars — 16 Full HD keyframes](reports/bevy_showcase/dungeon_contact_sheet.jpg)

![M32 Suzhou Peach-Blossom Terrace, 6 Martial Weapons, Suit Synergy & 13 Living-World Activities — 16 Full HD keyframes](reports/bevy_showcase/suzhou_living_contact_sheet.jpg)

![M28–M31 Peak Castle Acropolis, Cutaway Imperial Throne Hall & Silk Road Oasis — 16 Full HD keyframes](reports/bevy_showcase/peak_fortress_ultra_contact_sheet.jpg)

![M35 Museum-Grade CG Plate — Qinghe Northern Song Panorama](reports/bevy_showcase/cg/cg_qinghe_song_panorama.jpg)

![M21–M23 Menpai Martial Skills & Stormveil-Inspired Vertical Citadel — 16 keyframes](reports/bevy_showcase/citadel_contact_sheet.jpg)

![M20 Qinggong Rooftop Parkour, High-Rise Window Breach, Wudang Cliffs & Bianjing Fanlou — 12 keyframes](reports/bevy_showcase/qinggong_contact_sheet.jpg)

</details>

---

## Highlights

- **Unified 6-Pillar Real-World & Historical Survey Consolidation (`M40` — `6 / 6 PASS, 100.0/100`):**
  - **Historical Song Census & CHGIS**: 《元丰九域志》 (1080 CE) `23` circuits, **`15,888,889` households** (`76.27M` people @ `4.80/hh`), 《宋会要辑稿》 `8,850,520 贯` commercial tax weighting all `320` counties.
  - **Real Satellite SRTM/ETOPO DEM & D8 Hydrology**: `30` AWS Mapzen Terrarium SRTM tiles (`98°E–123°E, 21.5°N–41.5°N`) compiled into `song_china_dem_256.bin` (`max 5,530 m`, `2,223` D8 river cells; Kaifeng `74 m`, Hangzhou `16 m`, Chengdu `498 m`, Chang'an `417 m`, Taiyuan `792 m`) modulating `24 km` continent relief and powering the `1024×1024` *Qianli Jiangshan* `KeyM` Empire Atlas.
  - **WorldClim + FAO HWSD Soil + Song Medieval Warm Period (`+0.4°C`)**: Per-circuit climate/soil/yield priors wired into live gastronomy & trade.
  - **Yuanfeng Wage-Price & Coale–Demeny Life Tables**: Peng Xinwei official `和雇` wage (`100–200 文/日`, live `158 文/日`), rice (`60–110 文/斗`, live `76 文/斗`), urban Gini `0.38–0.46`, and 5-band mortality/fertility curves validated live in the 8th UI tab **`实测·志略`**.
  - **《平江图》 & 《营造法式》 (`1 宋尺 = 312 mm`) + USGS Spectral v7 & Flora of China**: Audits cutaway architectural storey/roof proportions (`100/100`) and mineral/botanical bounds across 6 elevational zones (`0–6,500 m`).
- **Deep Living Song Society, Non-Puppet Animation, `67M+` `ItemDna` & God-Tier Gastronomy (`M39`):**
  - **32 Kinship-Bound Tier-0 Citizens (`8` Households)** with 8-axis physiology, weather sheltering, `回春堂` clinic illness triage, pairwise `叉手礼` gossip, closed-loop `2%` `商税` commercial tax, authentic midnight-bustling `州桥夜市` schedules, and animated `朱漆三层食盒` takeout runners crossing `清河虹桥`.
  - **6 Root Causes of Puppet Movement Eliminated**: Stripped rigid pogo-bob/stretch, added critically-damped `HeroMotionSmoother`/`NpcMotionSmoother` banking, velocity-hysteresis stride-locked locomotion, full-rate `export_frame_step=1` HM08 GLBs, and doubled HM08 GPU-VAT density to **`128` frames (`32` frames/clip)**.
  - **`67,108,864+` Compositional Wuxia Equipment Engine (`1.07B` Engraved)** with strict material-domain coherence & two-strata tier gating (`1★–3★` historical Song → `4★–6★` Wuxia mythic) backed by a **4-Corridor Import/Export Supply Chain** (`明州市舶司`, `河西茶马丝路`, `江南大运河漕运`, `燕云北境矿林道`).
  - **Northern Song Gastronomy & Calligraphic Streets**: **`36` authentic Song creations** (from *Dongjing Menghua Lu*, *Shanjia Qinggong*, *Daguan Chalun*), 5-stage thermal chemistry, `冰窖` ice preservation, `4` Blender 5.3 culinary GLBs (`song_banquet_feast_set.glb`, `song_diancha_tea_set.glb`, `song_night_market_stall.glb`, `song_lacquer_foodbox.glb`), 7th UI Tab **`庖厨·珍馐`**, and `14` indoor/outdoor `NotoSerifSC` calligraphic plaques, couplets, wine flags, tavern `时令水牌` price boards, and Su Dongpo scrolls.
- **Unified `24 km × 24 km` Ring 0–3 Continent Streaming, World-Engine Overhaul & Historical HM08 Cast (`M24–M38`):**
  - `9` playable regions (`清河镇`, `西山药谷`, `南岸渔港`, `北境关隘`, `武当山`, `汴京御街·樊楼`, `听风悬城·镇岳天堡`, `祁连大漠·沧浪雪峰`, `姑苏桃花坞`) + `13` Ring 0/1 Hero Stamps + `324` async Ring 2/3 clipmap cells + `5` repeatable 7-chamber PCG underground tomb-cities (`0.00 m → -18.00 m` zero loading screen).
  - `DepthPrepass` Beer-Lambert refracted water, Simplex Hex-Tile + POM + 3D dipping strata terrain, box-projected parallax lattice windows, physical Rayleigh+Mie cumulus sky dome, Two-Point Eye-Level ArchViz (`F10`), and `16×` anisotropic `BC7+Zstd` KTX2 PBR assets reaching **`95.1/100`** peak photorealism.
  - Historically researched Northern Song CC0 MakeHuman HM08 cast (`6` archetypes `162.5→191 cm`, `27` joints, `10` FACS, `0` Qing/Western anachronisms) + `1,311` live HM08 GPU-VAT citizens (`3` draw batches) + 8-tab *Tianlong Babu* × *Tale of Wuxia* Controller-First Art Menu (live `512×640` 3D rotating Hero + *Soul Sacrifice Delta* 3-Page Offerings + *Elden Ring* 4-Slot Cross-HUD).
- **10 Menpai Martial Arts, 15-Substance Chemistry, Ridable Warhorse & Zen 5 Frontier Kernels (`M20–M40`):**
  - 10 articulated 3D Menpai skills (`天下无狗`, `飞龙在天`, `六脉神剑`, `破军重炮`, `绝脉寒波`, `北斗神兽天象阵`, `凌波洛神阵`, `达摩金钟掌`, `冰魄广寒莲`, `落英醉仙舞`), 15-substance chemistry (`Oil → FireSea`, `Water → IceSheet / ElectrifiedWater`), ridable Warhorse (`照夜玉狮子`), 4 trait-driven `轻功` styles & mid-air `轻功破窗`, and bit-exact Zen 5 `AVX-512 VBMI`/`VNNI`, `HashedTimingWheel`, Lisp-AOT, and `20M`-resident empire CSR kernels.

---

## How Jianghu Differs from Similar Projects

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia Action RPGs *(e.g. Where Winds Meet, Black Myth)* | Indie Wuxia Sandboxes *(e.g. Hero's Adventure, Taiwu Scroll, Tale of Immortal)* | Soulslike Vertical Action RPGs *(e.g. Elden Ring)* | Retro Wuxia MMORPGs *(e.g. TLBB 天龙八部, JX3 剑网3)* |
| --- | --- | --- | --- | --- | --- |
| **Real-World Survey Grounding** | **6 consolidated empirical pillars**: real SRTM satellite DEM, 1080 CE `15.89M`-hh census, WorldClim/FAO soil, Yuanfeng wage/price tables, 《营造法式》 `312 mm`, USGS spectra | Stylized fantasy-historical landscapes | Fictionalized or stylized historical stats | Pure dark-fantasy geography | Stylized zone maps & inflated MMO currency |
| **World Scale & Population** | **24 km Ring 0–3 continent + 2.82M km² atlas + `100k` SoA (`7.06 MiB`) / `20M` Empire (`610 MiB`)** with `1,311` 128-frame GPU-VAT citizens | Large curated 3D maps; low dynamic background population | Node-graph overworld maps with instanced scenes | Handcrafted world with static enemy spawns | Sharded server zones with fixed NPC spawn loops |
| **Living Society & Gastronomy** | **32 kinship citizens, 8-axis physiology, clinic triage, closed-loop `2%` `商税`, `36`-dish Song gastronomy, `67M+` `ItemDna` & 4-corridor trade** | Quest-scripted hubs and side minigames | Strong sect simulation, abstract 2D/menu presentation | Exploration & combat focus; minimal civil life | Daily-quest loops & auction house economy |
| **Combat, Chemistry & PCG** | **Hybrid *Soul Sacrifice* 3-Page Offerings + *Elden Ring* Cross-HUD + 10 Menpai skills + 15-substance chemistry + `5` PCG underground tomb-cities** | Third-person parry/combo action combat | Turn-based tactical grid or 2D combat | Stamina-gated melee & spell casting | Tab-target hotbar cooldown rotations |
| **Determinism & Frontier Perf** | **Pure Rust + Bevy ECS, Lisp-AOT, Hashed Timing Wheel, bit-exact AVX-512 VBMI/VNNI + AVX2/asm, automated 1080p photorealism & ArchViz CI** | Proprietary UE5/C++ pipelines; non-deterministic | Unity/C# or custom 2D engines; limited replay | Proprietary C++ engine; non-deterministic | Closed server/client MMOs with P2W monetization |
| **Monetization & Runtime** | **100% local offline native binary, zero P2W, zero cloud dependencies, source-available showcase** | Commercial / live-service F2P cosmetics | Commercial single-player | Commercial single-player | Live-service F2P / subscription |

---

## Verified Benchmarks

Measured from `tools/bevy_dev.ps1 -Action Verify -Release` and `-Action BenchM38` on AMD Ryzen AI MAX+ 395 (Zen 5 `AVX-512F/BW/VBMI/VNNI`) + RTX 4090 (full logs in [M40_UNIFIED_SURVEYS_AUDIT.md](reports/bevy_showcase/M40_UNIFIED_SURVEYS_AUDIT.md), [M39_LIVING_GASTRONOMY_AUDIT.md](reports/bevy_showcase/M39_LIVING_GASTRONOMY_AUDIT.md), and [QA_REPORT.md](reports/bevy_showcase/QA_REPORT.md)):

| Subsystem / Metric | Verified Frontier Result | Baseline / Budget | Speedup / Headroom |
| --- | --- | --- | --- |
| **Northern Song World & Real SRTM DEM** | `24 km × 24 km` Ring 0–3 continent + `256×256` real SRTM DEM (`max 5,530 m`, `2,223` D8 river cells) inside `2,822,400 km²` atlas (`9` regions, `5` PCG tombs) | `6 / 6` survey pillars | **`100.0/100` PASS** |
| **`100,000`-Agent `SimWorld` Tiered Step** *(all M39 life/gastronomy/trade + M40 6-pillar surveys active)* | **`0.209 ms`** mean (`0.207 ms` p50, `0.274 ms` p95) · **`7.06 MiB` (`74.0 B/agent`)** | `16.67 ms` @ 60 Hz | **`98.7%` headroom** (zero RAM bloat) |
| **Compact Song Empire SoA + CSR (`1,000,000` residents)** | **`0.021 ms/tick`** · **`30.5 MiB`** (`32 B/resident`, `23` Song circuits) | `16.67 ms` @ 60 Hz | **`99.9%` headroom** |
| **Compact Song Empire SoA + CSR (`20,000,000` residents)** | **`0.074–0.084 ms/tick`** · **`610.4 MiB`** (`32 B/resident`, bit-exact CSR) | `16.67 ms` @ 60 Hz | **`99.5%` headroom** |
| **Hashed Timing Wheel (`4,096` slots, `1M` pending / `25K` ops)** | **`0.092 ms`** (`48.1×–60.4×`) | `5.552 ms` `BinaryHeap` | **`48×–60×`** |
| **AVX-512 VBMI `vpermb` 64-Entry LUT Remap (`102,400 B`)** | **`0.70 µs`** (`18×–28.3×`) | `19.80 µs` scalar | **Bit-exact** |
| **Homoiconic Lisp S-Expr DSL → Branchless AOT Rust (`14` clauses)** | **`7.71 ns/tuple`** (`0.55 ns/clause`) | `95.14 ns/tuple` Forth VM | **`12.3×`** (bit-exact) |
| **AVX-512 VNNI `vpdpbusd` INT8 Micro-MLP (`64→64→32→8`)** | **`90.4 ns/eval`** (`11.06M` MLPs/s/core) | `903.6 ns/eval` scalar | **`9.9×–10.4×`** (bit-exact) |
| **Compositional Equipment `ItemDna` & HM08 GPU-VAT Crowd** | **`67,108,864`** types (`1.07B` engraved) · `128`-frame `1,267`-vert VAT (`1,311` citizens in `3` batches) | `0` runtime/shader errors | `0` track anomalies |
| **Automated Visual & Simulation Audits** | Peak **`95.1/100`** (`M33`), **`89.9/100`** (`M38`), **`87.5/100`** (`M40`), **`100.0/100`** ArchViz & Survey Compliance, **`99.8/100`** Open-World, **`100/100`** Song Society | `Max \|foot_gap\| = 0.000 m` | Clean |
| **Workspace Gates (`fmt`, `test --release`, `clippy -D warnings`)** | **`50 / 50` unit tests PASS**, **`0` clippy warnings** | All targets | Clean |

---

## Start Playing

### Prerequisites (Windows)

- [Rust with rustup](https://rustup.rs/) (pinned by `rust/rust-toolchain.toml` to **`1.97.1`**)
- Visual Studio C++ Build Tools with a Windows SDK
- Vulkan-capable GPU (discrete or integrated)
- Optional: `ffmpeg` (and Python 3 with Pillow/NumPy for `frame_review_qa.py`) on `PATH` if recording new `1080p` showcase MP4s & QA reports

### Launch & Benchmark Commands

```powershell
# Build and launch the interactive Bevy 0.20 3D client (release mode)
./tools/bevy_dev.ps1 -Action Play -Release

# Run the M38-M40 Zen 5 frontier + 20M Song Empire + Hashed Timing Wheel + Lisp-AOT benchmark
./tools/bevy_dev.ps1 -Action BenchM38 -Population 100000

# Run full workspace verification (fmt + 50/50 release tests + clippy -D warnings)
./tools/bevy_dev.ps1 -Action Verify -Release

# Or invoke Cargo directly from rust/
cd rust
cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000
```

### Controls

| Action | Keyboard / Mouse | Controller |
| --- | --- | --- |
| Move / Strafe / Camera Rotate | **W A S D** | **Left Stick** · **Right Stick** |
| Light Attack / Heavy Slash / 3-Page Offering Cast | **LMB / J** · **RMB / K** · **1 / 2 / 3** | **X / Y / B** · **Hold LB/RB + X/Y/B** · **RT** Charge |
| **Menpai Signature Skills** (`天下无狗`, `飞龙在天`, `六脉神剑`, `破军重炮`, `绝脉寒波`, `北斗天象阵`, `M32` skills) | **4 – 9** · **P** (cycle Menpai) | **LB + RB** Ultimate · **D-Pad ↑/←/→/↓** Cross-HUD |
| **`轻功` Cloud Leap / Rooftop Parkour / Mid-Air `轻功破窗`** | **Space** (multi-jump in air) | **A** |
| Mount / Dismount Northern Song Warhorse (`照夜玉狮子`) | **R** | **L3** |
| Context Interact (Gather, Cook, Inn, Clues, Levers, Chests, Crypts, Post-Station) | **V** / **E** | **A / Context** |
| Open 8-Tab **Ink-Scroll Art Menu** (`侠客行卷`, `庖厨·珍馐`, `实测·志略` + Live 3D Paperdoll) | **C** | **Start** · **LB/RB** switch tabs · **RS** rotate 3D Hero |
| Real-SRTM Artistic Song Cartographic Worldview (`舆图大观`) | **M** | **Select / Back** |
| Tracker Sense (`望气寻踪`) / Two-Point ArchViz Eye-Level Camera | **F8** · **F10** | — |
| Quick Post-Station Region Travel / Save & Load Multi-Slot JSON | **N** · **F5 / F9** | — |

---

## Workspace & Architecture

```text
rust/
├── Cargo.toml                 # 5-crate Rust 2024 workspace (Rust 1.97.1, Bevy 0.20.1)
├── crates/
│   ├── jianghu_core/          # Deterministic primitives, 7 RNG streams, 67M+ ItemDna equipment catalog & 6-pillar survey data
│   ├── jianghu_world/         # Real SRTM DEM, 24 km continent PCG, 9 regions, geology, cutaways, SpatialGraph & PCG tombs
│   ├── jianghu_sim/           # 100k SoA, 20M Empire CSR, life_sim, 36-dish gastronomy, 4-corridor trade, survey calibration, AVX-512/Lisp-AOT
│   ├── jianghu_client/        # Bevy 0.20.1 Vulkan renderer, WESL shaders, 128f GPU-VAT, 8-tab live 3D HUD, SFX/BGM & recorder
│   └── jianghu_bench/         # Headless 100k/20M throughput & bit-exact SIMD/Lisp/TimingWheel benchmark CLI
├── assets/                    # HM08 Song GLBs, 128f VAT, M39 culinary GLBs & 14 calligraphic signage PNGs, M40 SRTM DEM & BC7 KTX2
└── data/                      # Canonical skills, tiles, items & homoiconic song_rules.lisp
tools/
├── bevy_dev.ps1               # Portable build, verify, BenchM38, play & M1–M40 offscreen 1080p showcase runner
├── bake_m38_song_characters_blender.py  # Headless Blender 5.3 full-rate historical Northern Song HM08 baker
├── bake_m39_culinary_assets_blender.py  # Headless Blender 5.3 Song banquet, Diancha tea, night-market & foodbox baker
├── bake_m39_song_signage_textures.py    # Calligraphic Song plaque, couplet, tavern menu board & hanging-scroll generator
├── survey_ingest/consolidate_real_surveys.py  # 6-pillar real-world SRTM/census/climate/price/architecture/USGS ingestor
├── compile_song_lisp_rules.py # Homoiconic Lisp S-Expr DSL -> branchless AOT Rust compiler
└── frame_review_qa.py         # Automated photorealism, naturalism & lifetime-track frame reviewer
reports/bevy_showcase/         # M1–M40 QA_REPORT.md, perf/survey/gastronomy/ArchViz/CS2/Open-World audits, contact sheets & CG plates
lore/                          # Northern Song historical clothing, gastronomy, worldbuilding & faction references
godot/ & standalone/           # Earlier Godot 4.6.2 prototype & standalone snapshot preserved for reference
```

Further documentation:
[QA & Benchmark Report (M1–M40)](reports/bevy_showcase/QA_REPORT.md) ·
[M40 Real-World Survey Audit (`6/6 PASS`)](reports/bevy_showcase/M40_UNIFIED_SURVEYS_AUDIT.md) ·
[M39 Living Gastronomy & 67M+ ItemDna Audit](reports/bevy_showcase/M39_LIVING_GASTRONOMY_AUDIT.md) ·
[M38 Perf & Character Audit](reports/bevy_showcase/M38_PERF_AND_CHARACTER_AUDIT.md) ·
[Historical Song Character Study](docs/design/SONG_HISTORICAL_CHARACTER_STUDY.md) ·
[Song Gastronomy Study](docs/design/SONG_GASTRONOMY_CULINARY_STUDY.md) ·
[ArchViz Interior Audit (`100/100`)](reports/bevy_showcase/INTERIOR_ARCHVIZ_AUDIT.md) ·
[Open-World Audit (`99.8/100`)](reports/bevy_showcase/OPEN_WORLD_SONGSHARD_AUDIT.md) ·
[Engine ADR (`Bevy + Rust + ASM`)](docs/adr/0013-engine-bevy-rust-asm.md)

---

## Development & Verification

```powershell
# Format check, release unit tests (50/50), and warning-denying Clippy
./tools/bevy_dev.ps1 -Action Verify -Release

# Run Zen 5 frontier performance & bit-exactness benchmarks
./tools/bevy_dev.ps1 -Action BenchM38

# Re-record any offscreen 1080p Vulkan showcase capture & automated QA report
./tools/bevy_dev.ps1 -Action ShowcaseM40
./tools/bevy_dev.ps1 -Action ShowcaseM39
./tools/bevy_dev.ps1 -Action ShowcaseM38
./tools/bevy_dev.ps1 -Action ShowcaseM37
./tools/bevy_dev.ps1 -Action ShowcaseM36
```

---

## License

Copyright © 2026 Yang Peng (ForTe13X) — **All rights reserved** (source-available public showcase for personal evaluation and study). See [LICENSE](LICENSE) for full terms and third-party crate/asset exceptions.
