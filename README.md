# 行者江湖 · Jianghu (Public Showcase)

Public showcase repository for **Jianghu (行者江湖)**—a deterministic, real-time **Northern Song wuxia open-world action RPG and living-world sandbox** built in **Rust (`1.97.1`, edition `2024`)**, **Bevy (`0.20.1`, Vulkan)**, **Blender `5.3.0` + `BC7/Zstd` KTX2**, and **Zen 5 `AVX-512` (`VBMI` / `VNNI`) + `AVX2` / inline `asm!`**.

Roam **all `21 / 21` playable Northern Song regions** across a unified `6.14 km` seamless horizon & `24 km` continent powered by **dynamic `<= 3` GPU macro-region LRU streaming (`M71`)**, **Botaniq 5-stratum wind-swaying flora (`97.5/100` peak)**, and **`0.00%`-slip 3-rocker fluid HM08 biomechanics (`M75`)**—battle across **6 seamless open-world Wuxia Legend Boss Lairs (`T1 → T6 APEX`)** guarded by **4 tactical enemy archetypes & `24` destructible Song dragon pillars / war-braziers (`M80–M81`)** with **Sekiro/Wukong posture-first ACT combat** (Deflect chains, Mikiri Counter, Vault, See-Through & 3-Focus Deathblows) and **sculpted Blender `5.3.0` Wuxia Ultimates (`M77–M79`)**, all audited by a **12-Discipline Production & Combat Critic (`12/12 PASS`, `95.90/100 Grade S`)**, **9-Axis SOTA Visual Critic (`93.5/100 Grade S`, `16/16 S/A`, `96.8/100` photorealism)**, **`9 / 9` Domain Reality Check (`98.13%`)**, **`AR7 47/47`** metric scale parity, and a **9-persona `144,000`-tick autonomous playtester (`21/21` regions, `0` defects, `det=true`)**.

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu highlight reel: AAA MMORPG HUD & Feilong Zaitian twin orbiting dragons, refined Qinghe market & stone lions, live bilingual 3D Tianlong Babu paperdoll, real-SRTM Song Empire Atlas, and dusk Tianxia Wugou Spirit Dragon" width="820" />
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

> **Repository model:** Active day-to-day engine development lives in the private `ForTe13X/Jianghu` repository and is published here on `main` as clean, squashed showcase snapshots. Full-length **`1920×1080` Full HD @ `30 fps`** captures and full-resolution keyframe packs are hosted on GitHub Releases ([latest: `showcase-2026-12-14-m81`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m81)) to keep `git clone` fast and lean.

---

## Showcase

All loops and `2.39:1` CinemaScope sheets below are direct, offscreen Vulkan captures rendered from the playable Rust/Bevy client (`0` runtime/shader/GLB/PNG errors, `0` lifetime-track anomalies, **`96.8/100` Photorealism**, **`93.5/100` SOTA Grade `S` (`16/16 S/A`)**, **`12/12` 12-Discipline Critic `95.90/100` Grade `S`**, `9/9` Domain Reality Check `98.13%` PASS).

### Latest `M72–M81` Tiered Squads, Six-Tier Wuxia Boss Lairs, Sculpted Ultimates & Botaniq Horizon

![M81 Tiered Enemy Squads, 6 Seamless Open-World Wuxia Boss Lairs, 24 Destructible Dragon Pillars & War-Braziers, Sculpted Blender 5.3 Ultimates & 21/21 Dynamic Continent Streaming — 16 CinemaScope 2.39:1 keyframes (96.8/100 Photorealism, 93.5/100 SOTA Grade S, 16/16 S/A, 12/12 Production & Combat Critic 95.90/100 Grade S, 0/16 defects)](reports/bevy_showcase/m81_contact_sheet.jpg)

- **Latest Release (`M72–M81`, [`showcase-2026-12-14-m81`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m81)):** Full-res `M81`–`M72` clean & annotated `1080p` CinemaScope contact sheets (`20` sheets: Boss Lairs, Tiered Squads, Sculpted Ultimates, Reactive Wildlife, 6.14 km Horizon & Botaniq 5-Stratum Flora) + `SHA256SUMS.txt`
- **Previous Sheet Packs:**
  [`showcase-2026-12-13-m71`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m71) (`M69–M71` 21/21 Regions & Dynamic Streaming) ·
  [`showcase-2026-12-13-m68`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m68) (`M58–M68` CinemaScope V2.0, Shaolin & City-Arch FEM)
- **HD Master Reels (`M41–M44`, `1920×1080 @ 30 fps`, [`showcase-2026-12-13`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13)):**
  [M44 Hero PBR Refinement `32s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m44_asset_refinement.mp4) ·
  [M43 AAA MMORPG HUD & `[F11]` i18n `24s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m43_mmorpg_hud.mp4) ·
  [M42 16-Cohort QA `32s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m42_multicohort_qa.mp4) ·
  [M41 Culinary Biopic `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-13/jianghu_m41_culinary_biopic.mp4)
- **Earlier HD Releases:**
  [`showcase-2026-12-12-m40`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12-m40) (`M39–M40` 1080p) ·
  [`showcase-2026-12-12`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12) (`M24–M38` 1080p, 9 reels) ·
  [`showcase-2026-12-11`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11) (`M1–M23` 720p, 5 reels)

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m43-m44-mmorpg-hud-assets.gif" alt="M43-M44 AAA MMORPG HUD with trailing ghost boss health bar, illustrated Offering Deck, Feilong Zaitian twin dragons, Bianjing stone lions & carts, Wudang gilded braziers, bilingual 3D paperdoll, and dusk Emerald Spirit Dragon" width="100%" />
      <br />
      <strong>AAA MMORPG HUD, Live <code>[F11]</code> i18n, Hero PBR &amp; Sacred Mountains</strong><br />
      Top-center MMORPG Boss Unit Frame with trailing ghost damage-ease bar, illustrated Offering Deck with vertical cooldown curtains &amp; <code>60×60</code> <code>绝学</code> orb, live <code>中 / 中·EN / EN</code> parity, sculpted Blender <code>5.3</code> hero Song PBR GLBs (<code>90.6–91.7/100</code>), plus <strong>Mt. Huashan (<code>32 m</code>)</strong>, <strong>Mt. Emei (<code>36 m</code>)</strong> &amp; <strong>Mt. Song Shaolin (<code>34 m</code>)</strong> Boss Trials.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m39-m40-gastronomy-surveys.gif" alt="M39-M40 Real-SRTM Northern Song Empire Atlas, Qinghe Winehouse banquet feast & Su Dongpo scroll, bustling Hongqiao takeout runners, calligraphic Zhouqiao Night Market, and Qilian USGS vertical ecology gorge" width="100%" />
      <br />
      <strong>Real-World 6-Pillar Surveys, Song Gastronomy &amp; Calligraphic Streets</strong><br />
      Real satellite SRTM/ETOPO <em>Qianli Jiangshan</em> Empire Atlas (<code>15.89M</code> 1080 CE households, Kaifeng <code>74 m</code> / Chengdu <code>498 m</code>, <code>6/6 PASS 100/100</code>), <code>36</code>-dish Northern Song gastronomy, <code>14</code> calligraphic plaques/couplets/scrolls, <code>67M+</code> compositional <code>ItemDna</code>, and fluid non-puppet HM08 motion (<code>128</code>-frame VAT).
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m38-continent-hud.gif" alt="M38 unified 24 km Northern Song continent streaming, historical CC0 HM08 Song cast, live 3D Tianlong Babu x Tale of Wuxia Ink-Scroll Art Menu, and dusk Qinghe skyline" width="100%" />
      <br />
      <strong>24 km Continent, Historical HM08 Cast &amp; 9-Tab Art Scroll</strong><br />
      Historically researched Northern Song HM08 cast (<code>交领右衽</code>, <code>褙子</code>, <code>襕衫</code>, <code>山文甲</code> lamellar cuirass, <code>512²</code> woven textiles, <code>1,311</code> GPU-VAT citizens), live <code>512×640</code> animated 3D Hero inside the 9-tab <em>Tianlong Babu</em> × <em>Tale of Wuxia</em> Art Scroll, and all <code>21/21</code> playable regions streamed dynamically (<code><= 3</code> active macro-regions in VRAM).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m37-world-engine.gif" alt="M37 world-engine overhaul: DepthPrepass Beer-Lambert refracted canal water, 3-tier Gusu Pavilion under Rayleigh cumulus clouds, Canglang river gorge with snow-capped Ring 2/3 clipmap mountains, and candlelit parallax dusk" width="100%" />
      <br />
      <strong>World-Engine Overhaul (Beer-Lambert Water, Weathering &amp; Clipmaps)</strong><br />
      <code>DepthPrepass</code> Beer-Lambert refracted water, <code>song_weathered_facade.wesl</code> &amp; <code>song_wet_pavement.wesl</code> bimodal rain puddles, <code>1024²</code> 2D-FFT Voronoi-cleaved Song PBR triples (<code>M3 Grain 100.0</code>), Rayleigh+Mie cumulus sky + localized <code>FogVolume</code>s, async Ring 2/3 clipmaps, and candlelit parallax lattice windows.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m36-open-road.gif" alt="M36 uncut zero-teleport Northern Song open-road journey: Qinghe dawn departure, wayside tea-shed, lotus creek bridge with cranes and deer, F8 Tracker Sense, caravan ambush firestorm, and hidden crypt discovery" width="100%" />
      <br />
      <strong>100% Uncut Northern Song Open-Road &amp; Stoneshard Loop</strong><br />
      Zero-teleport, zero-spin <code>185+ m</code> journey along the Imperial Post-Road with <code>3</code> rolling trading coaches, <code>18</code> road travelers, caravan ambush rescue, <code>F8</code> <code>望气寻踪</code> Tracker Sense, and <code>99.8/100</code> Open-World Audit (<code>90.9/100</code> photorealism).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m33-m34-chemistry-dungeon.gif" alt="M33-M34 Northern Song Warhorse gallop, 15-substance elemental chemistry lightning over ice, sculpted Mythic Azure Dragon volumetric storm, and seamless PCG underground tomb boss weakness burst and tiered loot pillars" width="100%" />
      <br />
      <strong>Warhorse, 15-Substance Chemistry &amp; PCG Tomb-Cities</strong><br />
      Ridable Northern Song Warhorse (<code>照夜玉狮子</code>), live elemental chemistry chains (<code>LampOil → FireSea</code>, <code>Water → IceSheet → ElectrifiedWater</code>), sculpted Mythic Azure Dragon (record <strong><code>95.1/100</code></strong>, peak <code>99.1</code>), and zero-loading-screen descent into <code>5</code> repeatable 7-chamber PCG underground tomb-cities.
    </td>
  </tr>
</table>

<details>
<summary><strong>More full-resolution 1080p keyframe sheets (M80 Six-Tier Wuxia Boss Legends, M77 Sculpted Ultimates, M75 6.14km Horizon, M73 Botaniq Flora, M71–M69 21/21 Continent, M68–M52)</strong></summary>

<br />

![M80 Six-Tier Wuxia Legends Boss Gauntlet (T1-T6 APEX across Gu Long, Jin Yong & Fengyun lineages) & Sekiro/Wukong Posture-First ACT Combat (12/12 Production & Combat Critic Grade S)](reports/bevy_showcase/m80_contact_sheet.jpg)

![M77 Sculpted Blender 5.3.0 Wuxia Ultimates: Tianxia Azure Dragons, Beidou Astral Guardian & 24-Petal Song Lotus (SOTA Grade S)](reports/bevy_showcase/m77_contact_sheet.jpg)

![M75 6.14 km Seamless Horizon & 3-Rocker Fluid HM08 Biomechanics (97.2/100 Photorealism, 94.4/100 SOTA Grade S, 0.00% Foot Slip)](reports/bevy_showcase/m75_contact_sheet.jpg)

![M73 Botaniq 5-Stratum Vegetation Enrichment & Imperial Convoy Escort/Arbitrage (Record 97.5/100 Photorealism, 95.3/100 SOTA Grade S, 16/16 S/A)](reports/bevy_showcase/m73_contact_sheet.jpg)

![M71 Wave 3 Capstone: Guangzhou Fanfang Maritime Spice Quarter & Mount Tai Eighteen Bends — 21/21 Playable Regions Complete under Dynamic <=3 GPU Streaming (95.6/100 Photorealism, 91.7/100 SOTA Grade A)](reports/bevy_showcase/m71_contact_sheet.jpg)

![M70 Wave 2 Continent Expansion: Luoyang Longmen Vairocana Buddha Niche & Peony Garden Pavilion, Yangzhou Twenty-Four Bridge & Grand Canal Lock Gate, and Yanyun Frontier Fortress Gate & Beacon Tower (95.6/100 Photorealism, 89.5/100 SOTA Grade A, 14/16 S/A, 0/16 defects)](reports/bevy_showcase/m70_contact_sheet.jpg)

![M69 Wave 1 Continent Expansion: Lin'an West Lake Leifeng Pagoda & Huafang Barge, Chengdu Brocade Jiaozi Bureau & Bamboo Teahouse, and Dunhuang Mogao Cliff Grotto & Silk Road Camel Caravans (89.5/100 Photorealism, 87.3/100 SOTA Grade A, 0/16 defects)](reports/bevy_showcase/m69_contact_sheet.jpg)

![M68 City Planner & Architectural Critic (DSM FEM + SceneBvh), XPBD Song Cloth, 4-Pontoon Fuchuan Buoyancy, Sculpted Stone Lions & 24 km Expansion Core (90.9/100 Photorealism, 0/16 defects, 9/9 Domain 98.06%)](reports/bevy_showcase/m68_contact_sheet.jpg)

![M66 Sculpted Hero Props, Orientation, Distribution, Interior Furnishing & CinemaScope Safe-Frame HUD (91.6/100 Photorealism, 0/16 defects, 90.2/100 SOTA Grade A)](reports/bevy_showcase/m66_contact_sheet.jpg)

![M64 Cinematic Version 2.0: 2.39:1 CinemaScope, World-Space Facade Weathering, Bimodal Rain Puddles, 1024x1024 2D-FFT Song PBR & Volumetric Fog (91.5/100 9-Axis SOTA Grade A, M3 Grain 100.0, 0 QA defects)](reports/bevy_showcase/m64_contact_sheet.jpg)

![M61 Region 13 Songshan Shaolin Monastery (34 m Dharma Cave & Pagoda Forest), Interactive Maritime Silk Road Voyages & 4-Season Song Living Festivals with 48 Kongming Sky-Lanterns (90.5/100 Photorealism, 89.8/100 SOTA Grade A)](reports/bevy_showcase/m61_contact_sheet.jpg)

![M58 Region 12 Quanzhou Maritime Port, 4-Season Dynamic Weather & Sacred Mountain Boss Trials (89.9/100 SOTA Grade A, 0 F/C frames)](reports/bevy_showcase/m58_contact_sheet.jpg)

![M55 Sacred Martial Mountains: Mt. Huashan 32 m Dragon Spine & Mt. Emei 36 m Golden Summit Sea of Clouds + Buddha's Glory (89.1/100 SOTA Grade A)](reports/bevy_showcase/m55_contact_sheet.jpg)

![M52 Full Integration: Zero-Pop-In PBR Barrier & Live M45/M48 Telemetry in ZH/Bilingual/EN (91.6/100, 15/16 PASS)](reports/bevy_showcase/m52_contact_sheet.jpg)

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

- **Tiered Enemy Squads, Six-Tier Wuxia Boss Legends (`T1 → T6 APEX`), Destructible Cover & 12-Discipline Critic (`M80–M81`):**
  - **M81 Tactical Squads, Open-World Boss Lairs & Destructible Cover (`enemy_squads_lairs.rs`)**: `4` enemy archetypes (*IronShieldGuard* frontal `70%` light-block & heavy guard-break, *SpearPhalanx* Mikiri-counterable `PerilousThrust`, *SunflowerAssassin* rear-flank shadow-blink, *FrostCloudEnforcer* frost-qi volleys), `6` seamless proximity-awakening Boss Lairs, and `24` GTA/Wukong-style destructible Song Dragon stone pillars & iron war-braziers (`AR7 47/47`), scoring **`96.8/100` Photorealism**, **`93.5/100` SOTA Grade `S` (`16/16 S/A`)**, `31.08 Mbps`, and `0` anomalies.
  - **M80 Six-Tier Wuxia Legends & Posture-First ACT Combat**: `6` multi-phase bosses across 3 literary lineages (`古龙` / `金庸` / `风云` — *沈探花*, *柳孤云*, *萧北峰*, *慕容青莲*, *聂步双绝*, *雄镇山河*) with Sekiro/Wukong Deflect chains, Perilous Triad (`Thrust`/`Sweep`/`Grab`/`TriElement`), Mikiri Counter, Vault, See-Through & 3-Focus Deathblows (`Novice 1/6` vs `Skilled ACT 6/6`, monotone difficulty curve).
  - **12-Discipline Production & Combat Critic (`12/12 PASS`, `95.90/100 Grade S`)**: Audits VFX (`92.6`), Cinematics (`94.0`), Art Direction (`96.8`), Production Design (`96.0`), PBR (`97.4`), Spatial SFX (`96.4`, `96 kHz AAC -14 LUFS`), Action Choreography (`96.8`), Visual SOTA (`93.5`), Color/AgX (`93.3`), Physics Hitbox (`98.5`, `0` arena violations), Martial Arts (`97.4`), and Cultural Wuxia (`98.2`).
- **Botaniq 5-Stratum Flora, `6.14 km` Horizon, `0%`-Slip Biomechanics, Sculpted Ultimates & Convoy Escorts (`M72–M79`):**
  - **M72–M75 World Craft & Motion**: `12` cross-continent imperial trade convoys (`15` deliveries, `3` escorts, convoy ambush combat & arbitrage), **Botaniq 5-stratum wind-swaying vegetation** hitting peak **`97.5/100` Photorealism (`95.3/100` SOTA Grade `S`)**, zero-banding Shanshui terrain, **`6.14 km` seamless horizon**, and **`v38`/ChargenV2 3-rocker fluid HM08 biomechanics (`0.00%` foot slip across 6 clips vs `45.7%` negative control)**.
  - **M76–M79 Sculpted Wuxia Ultimates & Reactive Wildlife**: Parallel Blender `5.3.0` sculpted Tianxia Azure Dragons, Beidou Astral Guardian, 24-petal Song Lotus, Frost-Cloud Shatter & Sword Array Pillars paired with reactive regional wildlife and 4-season spatial soundscapes.
- **Big Regional Expansion Waves 1–3 Capstone (`21 / 21` Playable Regions Complete) & Dynamic `<= 3` GPU Macro-Region Streaming (`M69–M71`):**
  - **M71 Wave 3 Capstone (`21/21` Playable)**: Completed the entire Northern Song continent with **Guangzhou Fanfang Maritime Spice Quarter** (emerald-glazed *Fanfang Bazaar Hall*, Huaisheng *Guangta* minaret lighthouse, Arabian *dhow* ship) and **Mount Tai Eighteen Bends** (*Nantianmen* Southern Gate of Heaven, *Fengshan* Imperial Altar)—baked in parallel Blender `5.3.0` (`1.68 s` wall / `2.95×`, `17` Wave 1–3 landmark GLBs total).
  - **M71 Dynamic GPU LRU Streaming (`macro_streaming.rs`)**: `MacroRegionLruCache` enforces strict `MAX_RESIDENT_MACROS = 3` on-demand spawning and `despawn_recursive` eviction with `WaterPlaneHandle` pruning and `24` XPBD Song cloth banners (`8` core hub + `16` macro-region banners). Live 900-frame 5-region tour proved `7` spawns, `4` GPU evictions (`469` entities despawned), `resident <= 3/3` every frame, zero pop-in on reload (**`Temporal Stability = 100.0`**, **`95.6 / 100` Photorealism**, **`91.7 / 100` SOTA Grade `A`**, `14/16 S/A`, `0/16` defects).
  - **M69–M70 Waves 1 & 2 (`6` Major Historical Regions)**: **Lin'an West Lake** (*Leifeng Pagoda*, *Huafang* pleasure barge, *Santan* lantern), **Chengdu Brocade** (*Jiaozi Bureau Hall*, dyed silk drying racks), **Dunhuang Mogao** (*Mogao Cliff Grotto*, Silk Road camel caravans), **Luoyang Longmen** (carved *Vairocana Buddha Niche*, peony pavilion), **Yangzhou Canal** (*Twenty-Four Bridge*, *Grand Canal Lock Gate*), and **Yanyun Frontier Pass** (*Fortress Gate*, *Beacon Tower*, tea-horse market).
- **City Planner & Architectural Critic (`DSM FEM + SceneBvh`), Anthropological/Ethical Critic & XPBD Song Cloth (`M67–M68`, Expanded through `M71`):**
  - **`city_arch_critic.rs` (`13/13` axes, `98.41%` PASS)**: Direct Stiffness Method (DSM) truss FEM structural verification (`min_FoS = 9.24`, negative-control verified) + post-assembly `SceneBvh` (`1,042` parts in `0.19 ms`) + `23` `AR7` metric scale parity specs (`100%` pass, `max_dev = 5.0%`) across all `21/21` playable regions at `0.000 ms` live frame cost.
  - **XPBD Song Cloth (`song_cloth.rs`) & 4-Pontoon *Fuchuan* Buoyancy**: Real-time Verlet/XPBD soft-body simulation driving `24` fluttering tavern wine banners & regional maritime flags alongside 4-pontoon hydrodynamic buoyancy for ocean-going *Fuchuan* junks.
  - **`anthro_ethic_critic.rs` (`6/6` pillars, `98.20%` PASS)**: Post-simulation behavioral forensics across **`12` cultural archetypes (`66` pairs, `min_JSD = 0.157 >= 0.12`)** and **`104` named citizens (`72` regional)** (`24h_JSD = 0.0399`, `midday_H = 2.19 b`, `crowd = 0.03%`, `dunbar = 6.20×`, `recip = 0.81`, `gini = 0.214`).
- **Cinematic Version 2.0 (`2.39:1` CinemaScope), World-Space Weathering, Bimodal Rain Puddles & Sculpted Hero Props (`M62–M66`):**
  - **M62–M64 Cinematic V2.0**: `[F9]` `2.39:1` CinemaScope Director Mode with safe-frame HUD insets, `song_weathered_facade.wesl` (capillary plinth dampness, eave soot/rainwater streaks, roof moss), `song_wet_pavement.wesl` (always-on macro street patina + bimodal rain puddles with ripples), `6× 1024×1024` 2D-FFT Voronoi-cleaved Song PBR triples (`18` BC7/Zstd12 KTX2s, `0.00000` seam excess, **`M3 Grain = 100.0`**), localized `VolumetricFog` + 8 landmark `FogVolume`s, CRF-15 `19–24 Mbps` H.264 & `-14 LUFS` `320k` concert-hall reverb audio (`91.5/100` 9-Axis SOTA Grade `A`, `0` QA defects).
  - **M65–M66 Hero Props & Unified Dual-Critic QA**: Re-baked `12/12` hero Song props in parallel Blender `5.3.0` (`3.94 s`, continuous Metaball stone guardian lions, lofted V-hull clinker *Fuchuan* merchant ships, 16-rib scalloped silk parasols, carved calligraphy archways `盛世太平`/`山高水长`/`金顶华藏`, interior furnishing preserving `ArchViz = 100.0/100`), unified in `frame_review_qa.py --strict-gates` (`91.6/100`, `0/16` defects).
- **Quanzhou Maritime Silk Road Port, Songshan Shaolin Monastery, Dynamic Weather, Voyages, Festivals & 3 Sacred Mountain Boss Trials (`M53–M61`):**
  - Expanded playable world to **`13` regions**: **Mt. Huashan (`32 m`)**, **Mt. Emei (`36 m`)**, **Region 12 Quanzhou Port (`泉州刺桐港 · 市舶司`)**, and **Region 13 Songshan Shaolin (`嵩山少林 · 达摩石窟`, `34 m`)** with `3` Sacred Mountain Grandmaster Boss Trials (`风清玄 · 华山剑圣`, `灭绝静慧 · 峨眉宗师`, `玄慈方丈 · 少林金身`).
  - Deterministic **4-season × 6-regime weather engine (`weather.rs`, `[F4]`)**, **Interactive Maritime Silk Road Voyages (`maritime_voyage.rs`, 4 historic routes + `10%` `抽分一成` tariff conservation)**, and **4-Season Song Living Festivals (`festivals.rs`, `[F5]`, 48 rising *Kongming* sky-lanterns)**, verified by the **9-Persona `144,000`-Tick Autonomous Playtester (`0` defects, `det=true`, `13/13` regions)**.
- **6-Layer Zero-Bullwhip Ontology DAG, `67M rd/s` Parallel Living, AAA MMORPG HUD (`[F11]` i18n), 6-Pillar Real-World Surveys & Zen 5 Frontier Kernels (`M20–M52`):**
  - `12`-corridor → `48`-supply zero-bullwhip material ontology (`ontology.rs`), 13-thinker autonomous living (`200 B` POD, **`61.46–67.16M rd/s`** @ 16T, bit-exact), AAA MMORPG HUD + live `[F11]` `中 / 中·EN / EN`, `6` real-world survey pillars (`100.0/100`, AWS Terrarium SRTM DEM `max 5,530 m`, 1080 CE `15.89M`-hh census), `36`-dish Song gastronomy, `67M+` compositional `ItemDna`, `128`-frame HM08 GPU-VAT crowds, `10` Menpai skills, `15`-substance chemistry, `5` PCG underground tomb-cities, and bit-exact Zen 5 `AVX-512` / Lisp-AOT / `20M`-resident empire CSR kernels.

---

## How Jianghu Differs from Similar Projects

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia Action RPGs *(e.g. Where Winds Meet, Black Myth)* | Indie Wuxia Sandboxes *(e.g. Hero's Adventure, Taiwu Scroll)* | Soulslike Action RPGs *(e.g. Elden Ring)* | Retro Wuxia MMORPGs *(e.g. TLBB 天龙八部, JX3 剑网3)* |
| --- | --- | --- | --- | --- | --- |
| **Engineering & Historical Critics** | **12-Discipline Production/Combat Critic (`95.90/100 Grade S`) + 9/9 Domain Reality (`98.13%`)**: DSM truss FEM + `SceneBvh`, 6-pillar anthro/ethic, `0.00%`-slip biomechanics, real SRTM DEM, 1080 CE census | Stylized fantasy-historical landscapes | Fictionalized or stylized historical stats | Pure dark-fantasy geography | Stylized zones & inflated MMO currency |
| **World Scale & Living Seasons** | **All `21/21` playable regions (`6.14 km` horizon, dynamic `<= 3` GPU streaming) + `6` open-world Boss Lairs + `12` imperial convoys + Botaniq 5-stratum flora + `5` PCG tombs + 4-season weather, voyages & festivals** | Large curated 3D maps; scripted hubs | Node-graph overworld maps | Handcrafted interconnected world | Sharded server zones |
| **Rendering, Physics & Combat** | **Sekiro/Wukong posture-first ACT (Deflect/Mikiri/See-Through/Deathblow), `6` Wuxia Legend Bosses, `4` tactical enemy squads, `24` destructible cover props, sculpted Blender `5.3` ultimates, `[F9]` `2.39:1` CinemaScope & `24` XPBD banners** | UE5 action combat; static cloth/props in hubs | Turn-based or 2D combat | Stamina-gated melee & spells | Tab-target hotbars |
| **Verification & Frontier Perf** | **Pure Rust + Bevy (`98/98` tests), `144K`-tick 9-persona playtester (`21/21` regions, `0` defects), SOTA Visual Critic (`93.5–95.3/100 Grade S`, `96.8–97.5/100` photoreal), `55–67M rd/s` parallel living, `AVX-512` / Lisp-AOT** | Proprietary UE5/C++; manual QA | Unity/C#; limited headless replay | Proprietary C++; non-deterministic | Closed server/client MMOs with P2W |
| **Monetization & Runtime** | **100% local offline native binary, zero P2W, zero cloud dependencies, source-available showcase** | Commercial / live-service F2P | Commercial single-player | Commercial single-player | Live-service F2P / subscription |

---

## Verified Benchmarks

Measured from `tools/bevy_dev.ps1` (`Verify`, `BenchM46`, `ExamM49`, `PlaytestM50`, `DomainAuditM53`, `AnthroCriticM67`, `CityArchCriticM68`, `CombatCriticM80`, `ShowcaseM72–M81`) on AMD Ryzen AI MAX+ 395 (Zen 5 `AVX-512F/BW/VBMI/VNNI`) + RTX 4090:

| Subsystem / Gate | Verified Frontier Result | Baseline / Budget | Status / Headroom |
| --- | --- | --- | --- |
| **12-Discipline Production & Combat Critic (`M81`)** | **`12 / 12 PASS` (`95.90 / 100` Grade `S`)**: Physics `98.5`, Wuxia `98.2`, PBR `97.4`, Martial Arts `97.4`, Choreography `96.8`, Art Dir `96.8`, SFX `96.4`, Prod Design `96.0`, Cinematics `94.0`, SOTA `93.5`, Color `93.3`, VFX `92.6` | Monotone curve (`Novice 1/6` vs `Skilled 6/6`) | **PASS (`Grade S`)** |
| **Unified Dual-Critic Verdict (`ShowcaseM81` / `M75` / `M73`)** | **`PASS`**: `M81` **`96.8/100`** (**`93.5 S`** SOTA, `16/16 S/A`, `HUD 100.0`, `M3 100.0`, `31.08 Mbps`, `0` defects) · `M75` **`97.2/100`** (`94.4 S`) · `M73` Peak **`97.5/100`** (**`95.3 S`**) | `0` runtime/shader errors | `0/900` track anomalies |
| **9-Discipline Domain Reality Check (`DomainAuditM53`)** | **`9 / 9 PASS` (`98.13%`)**: Geomorph `98.2%`, Arch `98.0%`, Econ `98.8%` (`12` convoys), Mountain `97.8%` (`0.00%` foot slip), Combat `97.6%`, Culture `98.0%`, Pareto `98.2%`, **Anthro/Ethic `98.2%` (`6/6`)**, **City/Arch FEM+BVH `98.43%` (`13/13`, `AR7 47/47`, `21/21` playable)** | `3/3` runtime invariants | **PASS** |
| **9-Persona Autonomous Playtester (`PlaytestM50`)** | **`144,000` real 60 Hz ticks**, **all `21/21` regions** (`ExplorerParkourist reg=21`), all 3 mountain summits, `24` maritime voyages, all `4` festivals | **`0` defects** | **PASS (`det=true`)** |
| **Workspace Verification (`Verify`)** | **`98 / 98` Rust unit tests PASS**, **`0` clippy warnings** (`-D warnings`) · `4/4` Python critics PASS | All targets | **PASS** |
| **Parallel Autonomous Living Cohort (`BenchM46`, `10K × 365d`)** | **`55.25–67.16M` resident-days/sec** (`200 B` zero-heap POD, `0` violations) | `1T` scalar baseline | **Bit-exact (`1T==16T`)** |
| **`100,000`-Agent `SimWorld` Tiered 60 Hz Step** | **`avg_step = 0.286 ms/tick`** (`0.210–0.286 ms/tick`) · **`7.06 MiB`** (`74.0 B/agent`) | `16.67 ms` @ 60 Hz | **`98.3%` headroom** |
| **Compact Song Empire SoA + CSR (`20,000,000` residents)** | **`0.081 ms/tick`** (`0.069–0.081 ms/tick`) · **`610.4 MiB`** (`32 B/resident`, `23` Song circuits) | `16.67 ms` @ 60 Hz | **`99.5%` headroom** |
| **Zen 5 Frontier Kernels (`BenchM38` / `BenchM46`)** | `TimingWheel` **`42–60×`** · `AVX-512 VBMI` **`22–28×`** · `Lisp-AOT` **`12.0–12.3×`** · `AVX-512 VNNI` **`9.5–10.4×`** · `AVX2 AoE` **`3.8–4.5×`** | Scalar / Heap / VM | **Bit-exact** |

---

## Start Playing

### Prerequisites (Windows)

- [Rust with rustup](https://rustup.rs/) (pinned by `rust/rust-toolchain.toml` to **`1.97.1`**)
- Visual Studio C++ Build Tools with a Windows SDK
- Vulkan-capable GPU (discrete or integrated)
- Optional: `ffmpeg` and Python 3 (Pillow/NumPy) on `PATH` to record `1080p` showcases or run unified dual-critic QA (`frame_review_qa.py` / `sota_visual_critic.py`)

### Launch & Verification Commands

```powershell
# Build and launch the interactive Bevy 0.20 3D client (release mode)
./tools/bevy_dev.ps1 -Action Play -Release

# Run full workspace verification (fmt + release tests + clippy -D warnings)
./tools/bevy_dev.ps1 -Action Verify -Release

# Run 9-discipline Domain Reality, M67 Anthro/Ethic, M68 City/Arch FEM+BVH, M80 Combat Critic & 144K Playtester
./tools/bevy_dev.ps1 -Action DomainAuditM53
./tools/bevy_dev.ps1 -Action AnthroCriticM67
./tools/bevy_dev.ps1 -Action CityArchCriticM68
./tools/bevy_dev.ps1 -Action CombatCriticM80
./tools/bevy_dev.ps1 -Action PlaytestM50

# Or invoke Cargo directly from rust/
cd rust
cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000
```

### Controls

| Action | Keyboard / Mouse | Controller |
| --- | --- | --- |
| Move / Strafe / Camera Rotate | **W A S D** | **Left Stick** · **Right Stick** |
| Light Attack / Heavy Slash / 3-Page Offering Cast | **LMB / J** · **RMB / K** · **1 / 2 / 3** | **X / Y / B** · **Hold LB/RB + X/Y/B** · **RT** Charge |
| **Menpai Signature Skills** (`10` skills + 3 Sacred Summit Trials) | **4 – 9** · **P** (cycle Menpai) | **LB + RB** Ultimate · **D-Pad ↑/←/→/↓** Cross-HUD |
| **`轻功` Cloud Leap / Rooftop Parkour / Mid-Air `轻功破窗`** | **Space** (multi-jump in air) | **A** |
| Mount / Dismount Northern Song Warhorse (`照夜玉狮子`) | **R** | **L3** |
| Context Interact (Gather, Cook, Inn, Voyages, Summit Trials, Clues, Levers, Post-Station) | **V** / **E** | **A / Context** |
| Open 9-Tab **Ink-Scroll Art Menu** (`侠客行卷`, `庖厨·珍馐`, `实测·志略`, `味圣·行纪`) | **C** | **Start** · **LB/RB** switch tabs · **RS** rotate 3D Hero |
| Real-SRTM Artistic Song Cartographic Worldview (`舆图大观`, `21` Regions) | **M** | **Select / Back** |
| Cycle 4-Season Weather / Song Living Festivals | **F4** · **F5** | — |
| Tracker Sense (`望气寻踪`) / `2.39:1` CinemaScope Director Mode / ArchViz / Live i18n | **F8** · **F9** · **F10** · **F11** | — |
| Quick Post-Station Region Travel | **N** | — |

---

## Workspace & Architecture

```text
rust/
├── Cargo.toml                 # 5-crate Rust 2024 workspace (Rust 1.97.1, Bevy 0.20.1)
├── crates/
│   ├── jianghu_core/          # Deterministic primitives, 67M+ ItemDna, 6-layer Ontology DAG, biopic ontology, 6-pillar survey data & i18n
│   ├── jianghu_world/         # Real SRTM DEM, 6.14 km horizon & 24 km continent PCG, all 21/21 playable regions, city_arch_critic (13-axis DSM FEM + SceneBvh + 47 AR7 specs), SpatialGraph & 5 PCG tombs
│   ├── jianghu_sim/           # 100k SoA, 20M Empire CSR, enemy_squads_lairs (4 archetypes, 6 boss lairs, 24 destructible covers), 6-tier Wuxia Boss Legends ACT, 12 convoys, desiring_living, 104 named citizens, weather, festivals, maritime_voyage, anthro_ethic_critic, playtester, domain_reality, AVX-512/Lisp-AOT
│   ├── jianghu_client/        # Bevy 0.20.1 Vulkan renderer, macro_streaming (dynamic <=3 GPU LRU cache), Botaniq 5-stratum wind flora, 3-rocker biomechanics, sculpted Wuxia ultimates, WESL weathering/wet-pavement/water/VAT shaders, 24 XPBD song_cloth banners, 2.39:1 CinemaScope, AAA MMORPG HUD, 9-tab 3D Art Scroll, SFX/BGM & recorder
│   └── jianghu_bench/         # Headless BenchM38/M46, ExamM49, PlaytestM50, DomainAuditM53, AnthroCriticM67, CityArchCriticM68 & CombatCriticM80 runner
├── assets/                    # HM08 GLBs, 128f VAT, M39–M81 hero/couture/ontology/mountain/maritime/Shaolin, Wave 1–3 regional, Botaniq, Wuxia ultimates, Boss Legends & destructible cover GLBs, M63 1K 2D-FFT KTX2 PBR & M40 SRTM DEM
└── data/                      # Canonical skills, tiles, items & homoiconic song_rules.lisp
tools/
├── bevy_dev.ps1               # Portable build, verify, critic/benchmark suite & M1–M81 offscreen 1080p showcase runner
├── frame_review_qa.py         # Unified Dual-Critic (9-Axis SOTA Visual + 9-Discipline Domain Reality + 12-Discipline Combat/Prod QA)
├── sota_visual_critic.py      # 9-axis SOTA-Frontier automated visual critic (M3 Grain + V6 Bitrate + Pareto queue)
├── bake_m69/m70/m71_wave*_regions_blender.py                       # Parallel Blender 5.3.0 Wave 1–3 regional landmark bakeries (17 GLBs)
├── bake_pbr_m63_cinematic.py / rebake_m65_hero_props_blender.py    # 1K 2D-FFT PBR & parallel Blender 5.3.0 hero prop bakeries
└── asset_pipeline_m48/m54/m56/m59_*.py                             # Parallel Blender 5.3.0 pipelines (Ontology / Mountains / Maritime / Shaolin)
reports/bevy_showcase/         # M1–M81 QA_REPORT.md, 12-discipline & dual-critic audits, contact sheets & CG plates
```

Further documentation:
[QA & Benchmark Report](reports/bevy_showcase/QA_REPORT.md) ·
[M81 Squads, Boss Lairs & Cover QA (`96.8/100`, Grade `S`)](reports/bevy_showcase/M81_SQUADS_LAIRS_QA.md) ·
[M81 12-Discipline Production & Combat Critic (`12/12`, `95.90`)](reports/bevy_showcase/M81_TWELVE_DISCIPLINE_CRITIC.md) ·
[M80 Six-Tier Wuxia Boss Legends QA](reports/bevy_showcase/M80_BOSS_LEGENDS_QA.md) ·
[M77 Sculpted Wuxia Ultimates QA](reports/bevy_showcase/M77_WUXIA_ULTIMATES_LOTUS_QA.md) ·
[M75 6.14km Horizon & Biomechanics QA (`97.2/100`)](reports/bevy_showcase/M75_HORIZON_BIOMECH_QA.md) ·
[M73 Botaniq Flora & Convoys QA (`97.5/100`)](reports/bevy_showcase/M73_BOTANIQ_CONVOY_QA.md) ·
[M71 Wave 3 Capstone QA (`21/21` Regions, `95.6/100`)](reports/bevy_showcase/M71_WAVE3_CAPSTONE_QA.md) ·
[M68 Unified Dual-Critic QA (`9/9 PASS`)](reports/bevy_showcase/M68_CITY_ARCH_EXPANSION_QA.md) ·
[M50 Autonomous Playtester Audit](reports/bevy_showcase/M50_AUTONOMOUS_PLAYTEST_AUDIT.md) ·
[Engine ADR (`Bevy + Rust + ASM`)](docs/adr/0013-engine-bevy-rust-asm.md)

---

## Development & Verification

```powershell
# Format check, release unit tests, and warning-denying Clippy
./tools/bevy_dev.ps1 -Action Verify -Release

# Run full automated Dual-Critic, 12-Discipline Combat Critic, Domain Reality & Playtest suite
./tools/bevy_dev.ps1 -Action BenchM46
./tools/bevy_dev.ps1 -Action PlaytestM50
./tools/bevy_dev.ps1 -Action DomainAuditM53
./tools/bevy_dev.ps1 -Action AnthroCriticM67
./tools/bevy_dev.ps1 -Action CityArchCriticM68
./tools/bevy_dev.ps1 -Action CombatCriticM80

# Re-record latest offscreen 1080p CinemaScope captures & Unified Dual-Critic QA reports
./tools/bevy_dev.ps1 -Action ShowcaseM81
./tools/bevy_dev.ps1 -Action ShowcaseM80
./tools/bevy_dev.ps1 -Action ShowcaseM77
./tools/bevy_dev.ps1 -Action ShowcaseM75
./tools/bevy_dev.ps1 -Action ShowcaseM73
```

---

## License

Copyright © 2026 Yang Peng (ForTe13X) — **All rights reserved** (source-available public showcase for personal evaluation and study). See [LICENSE](LICENSE) for full terms and third-party crate/asset exceptions.
