# 行者江湖 · Jianghu (Public Showcase)

Public showcase repository for **Jianghu (行者江湖)**—a deterministic, real-time **Northern Song wuxia open-world action RPG and living-world sandbox** built in **Rust (`1.97.1`, edition `2024`)**, **Bevy (`0.20.1`, Vulkan)**, **Blender `5.3.0` + `BC7/Zstd` KTX2**, and **Zen 5 `AVX-512` (`VBMI` / `VNNI`) + `AVX2` / inline `asm!`**.

Roam a **unified `24 km × 24 km` streamed Northern Song continent** embedded inside a **2,822,400 km²** historical empire atlas (`9` playable regions + `13` Hero Stamps + `5` PCG underground tomb-cities), ride a Northern Song Warhorse across uncut imperial post-roads, interact with a **historically researched Northern Song CC0 MakeHuman HM08 cast** (`27` joints, `10` FACS, `6` somatotypes, `512²` woven *SongJin*/*Shanwenjia* textiles + `1,311`-citizen GPU-VAT crowds), manage gear & skills inside a ***Tianlong Babu* (`天龙八部`) × *Tale of Wuxia* (`侠客风云传前传`) controller-first Ink-Scroll Art Menu with a live 3D rotating Hero**, trigger **15-substance elemental chemistry** and **10 Menpai martial arts** alongside a ***Soul Sacrifice Delta* 3-Page Offering Switcher** and ***Elden Ring* 4-Slot Cross-HUD**, leap across curved *Yingzao Fashi* eaves with **`轻功`**, and scale deterministic empire simulation to **`20,000,000` residents in `610.4 MiB` at `0.083 ms/tick`**.

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu M33-M38 in-engine highlight reel: Historical Song HM08 cast on Hongqiao bridge, live 3D Tianlong Babu paperdoll, golden-dusk parallax windows with Tianxia Wugou Spirit Dragons, open-road caravan rescue, and sculpted Mythic Azure Dragon storm" width="820" />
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

> **Repository model:** Active day-to-day engine development lives in the private `ForTe13X/Jianghu` repository and is published here on `main` as clean, squashed showcase snapshots. Full-length **`1920×1080` Full HD @ `30 fps`** H.264 + `48 kHz` stereo audio captures are hosted as assets on the [latest release (`showcase-2026-12-12`)](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12) to keep `git clone` fast and lean.

---

## Showcase

All loops below are direct, offscreen Vulkan captures rendered from the playable Rust/Bevy client (`0` runtime/shader/GLB errors, `0` lifetime-track anomalies). **Full-length `1080p` HD videos with synthesized `48 kHz` stereo SFX & dynamic 4-theme Song modal BGM** are hosted on [`showcase-2026-12-12`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12):

- **Latest (`M24–M38`, `1920×1080 @ 30 fps`):**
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
      <img src="docs/media/showcase-m38-continent-hud.gif" alt="M38 unified 24 km Northern Song continent streaming, historical CC0 HM08 Song cast, live 3D Tianlong Babu x Tale of Wuxia Ink-Scroll Art Menu, and dusk Qinghe skyline" width="100%" />
      <br />
      <strong>M38 · 24 km Continent, Historical HM08 Cast &amp; TLBB × Wuxia HUD</strong><br />
      Historically researched Northern Song HM08 cast (<code>交领右衽</code>, <code>褙子</code>, <code>襕衫</code>, <code>山文甲</code> lamellar cuirass, <code>512²</code> woven textiles, <code>1,311</code> GPU-VAT citizens), live <code>512×640</code> animated 3D Hero inside the 8-slot <em>Tianlong Babu</em> paperdoll + <code>29</code> painted Song-ink icons, and seamless horseback streaming across <code>13</code> Hero Stamps (<code>89.9/100</code>, Detail <code>98.2</code>).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m37-world-engine.gif" alt="M37 world-engine overhaul: DepthPrepass Beer-Lambert refracted canal water, 3-tier Gusu Pavilion under Rayleigh cumulus clouds, Canglang river gorge with snow-capped Ring 2/3 clipmap mountains, and candlelit parallax dusk" width="100%" />
      <br />
      <strong>M37 · World-Engine Overhaul (Beer-Lambert Water, Sky &amp; Clipmaps)</strong><br />
      <code>DepthPrepass</code> Beer-Lambert refracted canal water (<code>song_water.wesl</code>), Simplex Hex-Tile + POM + 3D dipping strata terrain (<code>terrain_geo.wesl</code>), physical Rayleigh+Mie FBM cumulus sky dome, async Ring 2/3 distant terrain clipmaps (<code>324</code> cells over <code>24 km</code>), Two-Point Eye-Level ArchViz camera (<code>F10</code>), and candlelit box-projected parallax lattice windows (<code>song_lattice_window.wesl</code>).
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m36-open-road.gif" alt="M36 uncut zero-teleport Northern Song open-road journey: Qinghe dawn departure, wayside tea-shed, lotus creek bridge with cranes and deer, F8 Tracker Sense, caravan ambush firestorm, and hidden crypt discovery" width="100%" />
      <br />
      <strong>M36 · 100% Uncut Northern Song Open-Road &amp; Stoneshard Loop</strong><br />
      Zero-teleport, zero-spin <code>185+ m</code> journey along the Imperial Post-Road (<code>清河虹桥 → 杏花桑麻村 → 十里长亭·官道茶棚 → 翠溪石桥 → 姑苏桃花坞 → hidden crypt</code>) with <code>3</code> rolling trading coaches, <code>18</code> road travelers, caravan ambush rescue, <code>F8</code> <code>望气寻踪</code> Tracker Sense, and <code>99.8/100</code> Open-World Audit (<code>90.9/100</code> photorealism).
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m33-m34-chemistry-dungeon.gif" alt="M33-M34 Northern Song Warhorse gallop, 15-substance elemental chemistry lightning over ice, sculpted Mythic Azure Dragon volumetric storm, and seamless PCG underground tomb boss weakness burst and tiered loot pillars" width="100%" />
      <br />
      <strong>M33–M34 · Warhorse, 15-Substance Chemistry &amp; PCG Tomb-Cities</strong><br />
      Ridable Northern Song Warhorse (<code>照夜玉狮子</code>), live elemental chemistry chains (<code>LampOil → FireSea</code>, <code>Water → IceSheet → ElectrifiedWater</code>), sculpted Mythic Azure Dragon <code>苍龙破九霄</code> (record <strong><code>95.1/100</code></strong>, peak <code>99.1</code>), and zero-loading-screen descent into <code>5</code> repeatable 7-chamber PCG underground tomb-cities with weakness bosses &amp; <code>T1–T5</code> loot pillars.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-menpai-citadel.gif" alt="M21-M23 Menpai skills and Stormveil-inspired vertical citadel: Feilong Zaitian twin orbiting dragons, 2F keep window breach, 16m Zhongchong Jian Qi bazooka beam, and Big Dipper Celestial Guardian" width="100%" />
      <br />
      <strong>Menpai Arsenal &amp; Stormveil-Grade Peak Castle Acropolis</strong><br />
      Multi-route vertical fortress (<code>听风悬城 · 凌霄绝顶 · 镇岳天堡</code>, <code>0 → 22.4 m</code>) with shortcut winch levers, 3-storey cutaway Inner Keep &amp; Imperial Throne Hall, <code>飞龙在天</code> orbiting dragon sentries, <code>中冲剑 · 破军重炮</code> <code>16 m</code> Qi railgun, and <code>北斗神兽天象阵</code> Big Dipper Celestial Guardian.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-qinggong-world.gif" alt="M20 Qinggong rooftop parkour, 2F window breach into cutaway winehouse, Wudang Mountain cliffs and waterfalls, and Bianjing Fanlou imperial avenue" width="100%" />
      <br />
      <strong>轻功 Rooftop Parkour, 武当山 &amp; 汴京御街 · 樊楼</strong><br />
      Four trait-driven <code>轻功</code> styles with 60 Hz 3D cloud-jump physics across curved Song eaves, mid-air <code>轻功破窗</code> window breach with wood/paper splinters straight into cutaway 2F/3F interiors, Wudang stepped granite cliffs &amp; waterfalls (<code>0 → 10.8 m</code>), and Bianjing's 3-storey <code>樊楼</code> &amp; <code>4.2 m</code> sky-bridge.
    </td>
  </tr>
</table>

<details>
<summary><strong>Earlier milestone loops (M1–M19: 7-Day Multi-Region Odyssey &amp; 100k Crowd LOD)</strong></summary>

<br />

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-week-life.gif" alt="M15-M19 7-day Northern Song odyssey: South Fishery canal barges, 3-storey Qixia Academy case investigation, Heifeng Labyrinth lever/portcullis vault, and lantern-lit Hongqiao night market" width="100%" />
      <br />
      <strong>7-Day Living Song World &amp; Multi-Clue Investigations</strong><br />
      Foraging, cooking, 2F inn lodging, regional arbitrage trade, <code>4★–6★</code> ore forging, solvable 3-clue archival cases, and 5-chamber lever/portcullis labyrinths.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-combat-crowd.gif" alt="Real-time Offering Deck combat on Hongqiao bridge, indoor cutaway brawl with prop destruction, celestial sword-rain, and 1,600 simultaneous visible sculpted-robe NPCs" width="100%" />
      <br />
      <strong>Offering Deck Combat &amp; 100k-Agent Crowd LOD</strong><br />
      Dual-stick + Offering Deck combat seamlessly indoors and outdoors with destructible props and <code>1,600</code> simultaneous visible sculpted-robe NPCs drawn from a <code>100,000</code>-agent deterministic SoA world.
    </td>
  </tr>
</table>

</details>

<details>
<summary><strong>Full-resolution keyframe contact sheets &amp; CG art plates (M24–M38 + M1–M23)</strong></summary>

<br />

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

- **Unified `24 km × 24 km` Ring 0–3 Continent Streaming & `9` Playable Northern Song Regions (`M24–M38`):**
  - Seamless C¹ terrain welding from `±248 m` town hubs out through `9×9` Ring 0/1 live botanical/architectural streaming (`13` Hero Stamps such as `翠屏茶寮`, `杏花岗`, `玄陵古墓`, `汴河渡口`, `雁门哨关`) into async **Ring 2 (`96 m`) & Ring 3 (`384 m`)** distant terrain clipmaps (`324` cells / `42,496` tris) spanning `9` regions (`清河镇`, `西山药谷`, `南岸渔港`, `北境关隘`, `武当山 · 紫霄仙观`, `汴京御街 · 樊楼坊市`, `听风悬城 · 凌霄绝顶 · 镇岳天堡`, `祁连大漠 · 沧浪雪峰`, and `姑苏桃花坞 · 醉仙楼坊`) plus `5` repeatable 7-chamber **PCG Underground Tomb-Cities** (`0.00 m → -18.00 m` zero loading screen).
- **World-Engine Rendering Overhaul (`M37` Waves A+B+C + `M28–M33` Native `BC7+Zstd` KTX2 & Blender `5.3`):**
  - `DepthPrepass` Beer-Lambert refracted water (`song_water.wesl`), Simplex Hex-Tile + Parallax Occlusion Mapping + 3D dipping geological strata (`terrain_geo.wesl`), box-projected Song parallax lattice windows (`song_lattice_window.wesl`), physical Rayleigh+Mie FBM cumulus sky dome (`sky_clouds.rs`), Two-Point Eye-Level `ArchVizPerspective` (`F10`), and `16×` anisotropic `BC7+Zstd` KTX2 PBR assets achieving up to **`95.1 / 100`** automated photorealism (`100.0/100` ArchViz audit across `50/50` Grade `S` rooms, `99.0/100` CS2 urban audit).
- **Historical Northern Song CC0 MakeHuman HM08 Character Suite & GPU-VAT Crowds (`M38`):**
  - Six historically researched Song archetypes (`行者`, `林婉`, `苏文士`, `张掌柜`, `展捕头`, `镇山虎`) across `6` somatotypes (`162.5 → 191.0 cm`), `27` joints, `10` live FACS targets, authentic `交领右衽` lapels, `褙子`, `襕衫`, *Wujing Zongyao* 3D `山文甲` lamellar cuirass, `512²` woven textiles, zero Qing/Western anachronisms, and a `1,267`-vert `64`-frame HM08 GPU-VAT crowd rendering **`1,311` live citizens in `3` draw batches**.
- ***Tianlong Babu* (`天龙八部`) × *Tale of Wuxia* (`侠客风云传前传`) Controller-First HUD + *Soul Sacrifice Delta* & *Elden Ring* Combat UX (`M38`):**
  - Ink-scroll 6-tab Art Menu (`侠客行卷`) featuring a dedicated `512×640` `RenderTarget::Image` **live animated rotating 3D HM08 Hero** inside the classic 8-slot *Tianlong Babu* paperdoll, `29` bespoke procedural `96×96` Song-ink artistic icons, `24` live colored `灵玉` gem sockets, Radiant Hover Exposition Card, *Tale of Wuxia* Four Dimensions (`臂力/根骨/悟性/身法`), bottom-left **Elden Ring 4-Slot Diamond Cross-HUD (`十字御器槽`)**, and bottom-right **Soul Sacrifice Delta 3-Page Offering Switcher (`一 锋刃 / 二 五行 / 三 擒拿`)**.
- **10 Menpai Martial Arts, 15-Substance Chemistry, Ridable Warhorse & `轻功` Verticality (`M20–M34`):**
  - Classic retro wuxia Menpai skills (`天下无狗`, `飞龙在天`, `六脉神剑 · 游龙剑气`, `中冲剑 · 破军重炮`, `少商剑 · 绝脉寒波`, `北斗神兽天象阵`, `凌波洛神阵`, `达摩金钟掌`, `冰魄广寒莲`, `落英醉仙舞`), live elemental substance chains (`OilPressVat → LampOil → FireSea`, `WaterCistern → Water → IceSheet / ElectrifiedWater`, `HerbalMist`), ridable Northern Song Warhorse (`照夜玉狮子`), 6 sculpted martial weapons with 6-piece Suit Synergy (`套装共鸣`), `4` trait-driven `轻功` styles, and mid-air `轻功破窗` breaches into walkable `1F–3F` cutaway rooms.
- **Ancient High-Performance Languages & Zen 5 Frontier Simulation Kernels (`M38`):**
  - Integer/millimetre deterministic kernel with `7` named RNG streams, `HashedTimingWheel` (`60.35×` faster than `BinaryHeap`), Homoiconic Lisp S-Expr DSL → branchless AOT Rust (`12.33×` faster than Forth VM), bit-exact **`AVX-512 VBMI` `vpermb`** (`28.29×`) & **`AVX-512 VNNI` `vpdpbusd` INT8 Micro-MLP** (`10.00×`, `90.4 ns/eval`), and Compact Song Empire SoA + CSR Spatial Index scaling to **`20,000,000` residents in `610.4 MiB` (`32 B/resident`) at `0.083 ms/tick`**.

---

## How Jianghu Differs from Similar Projects

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia Action RPGs *(e.g. Where Winds Meet, Black Myth)* | Indie Wuxia Sandboxes *(e.g. Hero's Adventure, Taiwu Scroll, Tale of Immortal)* | Soulslike Vertical Action RPGs *(e.g. Elden Ring)* | Retro Wuxia MMORPGs *(e.g. TLBB 天龙八部, JX3 剑网3)* |
| --- | --- | --- | --- | --- | --- |
| **World Scale & Population** | **24 km Ring 0–3 streamed continent + 2.82M km² atlas + `100k` SoA (`7.06 MiB`) / `20M` Empire (`610 MiB`)** with `1,311` GPU-VAT citizens in `3` batches | Large curated 3D maps; low dynamic background population | Node-graph overworld maps with small instanced encounter scenes | Handcrafted interconnected world with static enemy spawns | Sharded server zones with fixed NPC spawn loops |
| **Combat & Chemistry** | **Hybrid *Soul Sacrifice* 3-Page Offerings + *Elden Ring* Cross-HUD + 10 Menpai ARPG/shooter skills + 15-substance chemistry** indoors & outdoors | Third-person parry/combo action combat | Turn-based tactical grid or top-down 2D bullet/skill combat | Stamina-gated melee & spell casting | Tab-target hotbar cooldown rotations |
| **Verticality, Cutaways & PCG** | **Walkable multi-storey Song cutaways (`1F–3F`) + rooftop `轻功` + `轻功破窗` + `5` repeatable 7-chamber PCG underground tomb-cities** | Outdoor parkour; most interiors static or separated | Flat 2D tile interiors or menu-driven buildings | Multi-level castles & shortcuts, non-cutaway interiors | Fixed camera / limited rooftop & interior interactivity |
| **Historical Authenticity & Living World** | **Period-accurate Northern Song HM08 cast (`0` Qing/Western anachronisms), uncut open-road coaches, 13 living activities, 677-transfer supply chain & 3-clue cases** | Cinematic fantasy-historical hubs | Strong sect simulation, abstract 2D/menu presentation | Exploration & combat focus; minimal civil life | Daily-quest loops & auction house economy |
| **Determinism & Frontier Perf** | **Pure Rust + Bevy ECS, Lisp-AOT rules, Hashed Timing Wheel, bit-exact AVX-512 VBMI/VNNI + AVX2/asm, automated 1080p photorealism & ArchViz CI** | Proprietary UE5/C++ pipelines; non-deterministic | Unity/C# or custom 2D engines; limited headless replay | Proprietary C++ engine; non-deterministic | Closed server/client MMOs with P2W monetization |
| **Monetization & Runtime** | **100% local offline native binary, zero P2W, zero cloud dependencies, source-available showcase** | Commercial / live-service F2P cosmetics | Commercial single-player | Commercial single-player | Live-service F2P / subscription |

### What Makes the Architecture Distinct

1. **Retro wuxia spectacle meets modern controller-first ARPG & chemistry depth.** Classic Menpai iconography (`天下无狗`, `飞龙在天`, `六脉神剑`, `破军重炮`, `北斗神兽天象阵`, `苍龙破九霄`) is rendered as real articulated 3D geometry interacting with a 15-substance elemental chemistry engine, driven by a live 3D *Tianlong Babu* paperdoll and *Soul Sacrifice Delta* × *Elden Ring* combat HUD—with zero P2W.
2. **Cutaway architectural verticality welded seamlessly to a 24 km continent and underground tombs.** Rooftops, sky-bridges, Stormveil-grade Peak Castle battlements, walkable `1F–3F` ArchViz interiors (`100/100` audit), uncut imperial post-roads, and `-18 m` PCG tomb-cities all share one continuous coordinate space with zero loading screens.
3. **Frontier CPU/GPU performance verified bit-exact.** From `HashedTimingWheel` (`60.35×`) and homoiconic Lisp-AOT compilation (`12.33×`) to inline `asm!` `AVX-512 VBMI`/`VNNI` (`28.29×` / `10.00×`) and `32 B/resident` empire CSR arrays (`20M` residents in `0.083 ms/tick`), simulation headroom stays above `98%` of the 60 Hz frame budget.
4. **Every milestone audited by reproducible offscreen Vulkan QA.** Automated frame-review photorealism scoring, `0`-anomaly lifetime-track grounding checks (`P95/Max |foot_gap| = 0.000 m`), ArchViz/CS2/Society/Open-World auditors, and `1080p` contact sheets ship right in [`reports/bevy_showcase/`](reports/bevy_showcase/QA_REPORT.md).

---

## Verified Benchmarks

Measured from `tools/bevy_dev.ps1 -Action Verify -Release` and `-Action BenchM38` on AMD Ryzen AI MAX+ 395 (Zen 5 `AVX-512F/BW/VBMI/VNNI`) + RTX 4090 (full logs in [M38_PERF_AND_CHARACTER_AUDIT.md](reports/bevy_showcase/M38_PERF_AND_CHARACTER_AUDIT.md) and [QA_REPORT.md](reports/bevy_showcase/QA_REPORT.md)):

| Subsystem / Metric | Verified Frontier Result | Baseline / Budget | Speedup / Headroom |
| --- | --- | --- | --- |
| **Northern Song World & Streamer** | `24 km × 24 km` Ring 0–3 continent (`13` Hero Stamps, `324` clipmap cells) inside `2,822,400 km²` atlas (`9` regions, `5` PCG tombs) | — | Zero loading screens |
| **`100,000`-Agent `SimWorld` Tiered Step** (`T0=169 / T1=3,251 / T2=96,580`) | **`0.211 ms`** mean (`0.225 ms` p50, `0.269 ms` p95) · `7.06 MiB` (`74.0 B/agent`) | `16.67 ms` @ 60 Hz | **`79×` headroom** |
| **Compact Song Empire SoA + CSR (`1,000,000` residents)** | **`0.021 ms/tick`** · **`30.5 MiB`** (`32 B/resident`, `23` Song circuits) | `16.67 ms` @ 60 Hz | **`99.9%` headroom** |
| **Compact Song Empire SoA + CSR (`20,000,000` residents)** | **`0.083 ms/tick`** · **`610.4 MiB`** (`32 B/resident`, bit-exact CSR) | `16.67 ms` @ 60 Hz | **`99.5%` headroom** |
| **Hashed Timing Wheel (`4,096` slots, `1M` pending / `25K` ops)** | **`0.092 ms`** | `5.552 ms` `BinaryHeap` | **`60.35×`** |
| **AVX-512 VBMI `vpermb` 64-Entry LUT Remap (`102,400 B`)** | **`0.70 µs`** | `19.80 µs` scalar | **`28.29×`** (bit-exact) |
| **Homoiconic Lisp S-Expr DSL → Branchless AOT Rust (`14` clauses)** | **`7.71 ns/tuple`** (`0.55 ns/clause`) | `95.14 ns/tuple` Forth VM | **`12.33×`** (bit-exact) |
| **AVX-512 VNNI `vpdpbusd` INT8 Micro-MLP (`64→64→32→8`)** | **`90.4 ns/eval`** (`11.06M` MLPs/s/core) | `903.6 ns/eval` scalar | **`10.00×`** (bit-exact) |
| **GPU-VAT HM08 Crowd Renderer (`1,311` live citizens)** | `1,267` verts / `64` frames in **`3` draw batches** (`<= 4,096` cap) | Per-entity CPU skinning | `695.5 KB` VAT buffer |
| **Automated Visual & Simulation Audits** | Peak **`95.1/100`** photorealism (`M33`), **`89.9/100`** (`M38`), **`100.0/100`** ArchViz (`50/50` Grade `S`), **`99.8/100`** Open-World, **`100/100`** Song Society | `0` runtime/shader errors | `0` track anomalies |
| **Workspace Gates (`fmt`, `test --release`, `clippy -D warnings`)** | **`41 / 41` unit tests PASS**, **`0` clippy warnings** | All targets | Clean |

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

# Run the M38 Zen 5 frontier + 20M Song Empire + Hashed Timing Wheel + Lisp-AOT benchmark
./tools/bevy_dev.ps1 -Action BenchM38 -Population 100000

# Run full workspace verification (fmt + release tests + clippy -D warnings)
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
| Open 6-Tab **Ink-Scroll Art Menu** (`侠客行卷` + Live 3D Paperdoll) | **C** | **Start** · **LB/RB** switch tabs · **RS** rotate 3D Hero |
| Artistic Song Cartographic Worldview (`舆图大观`) | **M** | **Select / Back** |
| Tracker Sense (`望气寻踪`) / Two-Point ArchViz Eye-Level Camera | **F8** · **F10** | — |
| Quick Post-Station Region Travel / Save & Load Multi-Slot JSON | **N** · **F5 / F9** | — |

---

## Workspace & Architecture

```text
rust/
├── Cargo.toml                 # 5-crate Rust 2024 workspace (Rust 1.97.1, Bevy 0.20.1)
├── crates/
│   ├── jianghu_core/          # Deterministic mm/integer primitives, 7 RNG streams, skills & cultivation
│   ├── jianghu_world/         # 24 km continent PCG, 9 regions, geology, cutaways, Stormveil SpatialGraph & PCG tombs
│   ├── jianghu_sim/           # 100k SoA, 20M Empire CSR, HashedTimingWheel, Lisp-AOT, AVX-512 VBMI/VNNI, society & open-road
│   ├── jianghu_client/        # Bevy 0.20.1 Vulkan renderer, WESL shaders, GPU-VAT, live 3D TLBB HUD, SFX/BGM & recorder
│   └── jianghu_bench/         # Headless 100k/20M throughput & bit-exact SIMD/Lisp/TimingWheel benchmark CLI
├── assets/                    # CC0 HM08 Song character GLBs, GPU-VAT buffers, BC7 KTX2 PBR, fonts & WESL shaders
└── data/                      # Canonical skills, tiles, items & homoiconic song_rules.lisp
tools/
├── bevy_dev.ps1               # Portable build, verify, BenchM38, play & M1–M38 offscreen 1080p showcase runner
├── bake_m38_song_characters_blender.py  # Headless Blender 5.3 historical Northern Song HM08 baker
├── compile_song_lisp_rules.py # Homoiconic Lisp S-Expr DSL -> branchless AOT Rust compiler
└── frame_review_qa.py         # Automated photorealism, naturalism & lifetime-track frame reviewer
reports/bevy_showcase/         # M1–M38 QA_REPORT.md, perf/ArchViz/CS2/Open-World audits, contact sheets & CG plates
lore/                          # Northern Song historical clothing, worldbuilding & faction references
godot/ & standalone/           # Earlier Godot 4.6.2 prototype & standalone snapshot preserved for reference
```

Further documentation:
[QA & Benchmark Report (M1–M38)](reports/bevy_showcase/QA_REPORT.md) ·
[M38 Perf & Character Audit](reports/bevy_showcase/M38_PERF_AND_CHARACTER_AUDIT.md) ·
[Historical Song Character Study](docs/design/SONG_HISTORICAL_CHARACTER_STUDY.md) ·
[ArchViz Interior Audit (`100/100`)](reports/bevy_showcase/INTERIOR_ARCHVIZ_AUDIT.md) ·
[Open-World Audit (`99.8/100`)](reports/bevy_showcase/OPEN_WORLD_SONGSHARD_AUDIT.md) ·
[CS2 Urban Audit (`99.0/100`)](reports/bevy_showcase/URBAN_PLANNING_CS2_AUDIT.md) ·
[Project Charter](PROJECT_CHARTER.md) ·
[Roadmap](ROADMAP.md) ·
[Engine ADR (`Bevy + Rust + ASM`)](docs/adr/0013-engine-bevy-rust-asm.md)

---

## Development & Verification

```powershell
# Format check, release unit tests (41/41), and warning-denying Clippy
./tools/bevy_dev.ps1 -Action Verify -Release

# Run M38 frontier performance & bit-exactness benchmarks
./tools/bevy_dev.ps1 -Action BenchM38

# Re-record any offscreen 1080p Vulkan showcase capture & automated QA report
./tools/bevy_dev.ps1 -Action ShowcaseM38
./tools/bevy_dev.ps1 -Action ShowcaseM37
./tools/bevy_dev.ps1 -Action ShowcaseM36
./tools/bevy_dev.ps1 -Action ShowcaseFidelity
./tools/bevy_dev.ps1 -Action ShowcaseDungeon
```

---

## License

Copyright © 2026 Yang Peng (ForTe13X) — **All rights reserved** (source-available public showcase for personal evaluation and study). See [LICENSE](LICENSE) for full terms and third-party crate/asset exceptions.
