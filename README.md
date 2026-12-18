<h1 align="center">行者江湖 · Jianghu</h1>

<p align="center">
  Deterministic Northern Song wuxia open-world action RPG &amp; living-world sandbox in <strong>Rust 1.97.1</strong> &amp; <strong>Bevy 0.20.1</strong>.
</p>

<p align="center">
  <a href="#whats-new-in-m94m111">M111 Highlights</a> ·
  <a href="#showcase">Showcase</a> ·
  <a href="#telemetry">Telemetry</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#comparison">Comparison</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#archive">Archive</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/kpi-strip-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/kpi-strip-light.svg">
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu M111 key metrics: 31/31 playable regions across 23/23 circuits (100% Full 3D, AR7 86/86), 87.8% honest Report-70 completion, 12-Discipline Critic Grade S (95.18) and 94.0 SOTA S, 0.073 ms 20M Empire step and 642 Rust tests" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu highlight reel: Stormveil Citadel Raid twin sculpted emerald dragons, Underground Tomb-City 3-mirror optical beam GI, Qinghe Winehouse Tyndall shafts, Lin'an West Lake lantern-boats, Companion Squad crimson bridge crossing, and Mount Tai sword-array ultimate" width="880" />
</p>

> **Repository model:** Active engine development lives in private `ForTe13X/Jianghu` and publishes here on `main` as clean squashed snapshots. Full-resolution `M94–M110` contact sheets, `1080p` dual-view capture &amp; `100%` Empire Atlas live on [**GitHub Releases (`showcase-2026-12-18-m110`)**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-18-m110).

---

## What's New in `M94–M111`

`M94–M111` completes **`100.0%` (`23 / 23`) Northern Song circuits in Full 3D** across **`31 / 31` playable regions** (`AR7 86/86`), lifts the **Report-70 Honest Full-Game Completion Ledger** to **`87.8%`** (`0 Critical · 0 High`, hash `ba0680f66c9f6c62`), and ships **5 major production &amp; presentation milestones**:

- **West Lake / Qinghe Craft, Fitted Cast, Hotkey Harmonization &amp; Ubiquity Audits (`M111`):** Unified `130+` Bevy craft commits onto `main` — West Lake interactive skiff crossing, boarding sightline/canopy cutaway, Su Causeway hillside planting, lotus beds &amp; ten-sided pagoda plinth; Qinghe 4-rafter closed tiled roofs, surveyed-beam market linen awnings, tea-shop counter cutaway &amp; rice-paper/paper-lamp exposure grade; fitted travelling coats/leg wraps, Gu bespoke face/eyelid/iris animation &amp; strict `historical_song_strict()` DNA; harmonized `[G]`/`[Ctrl+G]`, `[F8]`/`[Ctrl+F8]`, `[F12]`/`[Shift+F12]` hotkeys, corner 12-Shichen clock + sliding ink compass (`720p..4K` zero-overlap), `0` Clippy warnings across all 5 crates (**`642` Rust tests PASS**), and candid `VIS-01..26` / `SYS-01..24` ubiquity audits.
- **Guoman Huijuan (`国漫绘卷`) Dual Art-Style Mode &amp; ZH-Default UI (`M110`):** Defaults all player-facing HUD/Options/Atlas/ArchViz/`[F12]` surfaces to idiomatic Chinese (`UiLocale::Zh`, live `[F11]` switch, Wave 5A/5B localized), adds zero-recompile **`Guoman Huijuan` ↔ `Song Photoreal`** toggle (`[Ctrl+F8]`/`[O]`), `5` hand-painted ink-wash cutscene plates &amp; RGBA portraits, and Heluo-style teal-cyan branching choice UI (`[Ctrl+G]`).
- **Live `60 Hz` Skinned-Vertex ZeroClip BVH + Whole-Scene `FurnAffordanceSDF` (`M99` / `M109`):** Wires `ZeroClipRuntimePlugin` (exact Möller `TriangleBvh` + `4×` swept-capsule CCD + single-sided OGC cloth + `21`-obstacle dining SDF + walkable market contact probes) live at `60 Hz`, reducing `64`-actor Qinghe penetration `97.55 mm → 0.000 mm` in **`260 µs`** while keeping `SimWorld::state_hash()` bit-exact.
- **Wave 1–4 *Yingzao Fashi* GLB Upgrade (`11.05×`) &amp; Khronos Wave-5 `BC7`/`BC5` `KTX2` (`M107`):** Upgrades `15 / 15` (`100%`) signage PNGs to PoT Songti calligraphy, ships `45` Khronos-verified Zstd-18 `KTX2` files (`5.31 MiB`, `141`-entry manifest + live `ktx2_runtime.rs` loader), and boosts all `16 / 16` Wave 1–4 hero landmarks from `20.4k → 225.8k` tris (`AR7 max 2.48%`).
- **`100%` Song Empire, `8`-Chapter Campaign, `23`-Circuit Crises, `32`-Src Acoustics &amp; Playtest Recorder (`M94–M108`):** Closes Wave 5A/5B (`Jingdezhen`, `Wuchang`, `Lushan`, `Bianhe`, `Cangzhou`, `Luzhou`, `Zigong`), adds Imperial Bounty Boards (`M95`), Dual ISO/ArchViz `[F10]` (`M97`), `8`-chapter `31`-region campaign + `23`-circuit conserved crises + `32`-source spatial acoustics (`< 0.02 ms`) + `8/8` SLM firewall (`M105`), `10` outer bosses &amp; secret crypts (`M106`), and live human playtest telemetry recording (`--record-playtest` / `[Shift+F12]`, `M108`) — verified by **`642` Rust tests** (`0` warnings), **`144` unified Python tests**, and **`21 / 21`** auto-ratcheting critic gates.

---

## Showcase

Direct `2.39:1` CinemaScope Vulkan captures from the playable Rust/Bevy client (`0` runtime/shader errors, `0 / 900` track anomalies, **`96.0 / 100`** photorealism on `M96` `100%` Empire, **`94.0 / 100` SOTA Grade `S` (`16 / 16 S/A`)**, **`12 / 12` Production &amp; Combat Critic `95.18 / 100` Grade `S`**).

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-companions-raids.gif" alt="M83 and M89 Companion Squad co-op formation, Stormveil Citadel Raid twin dragons and light-sword array, frost shatter, and Mount Tai ultimate" width="100%" />
      <br />
      <strong><code>M83</code> / <code>M89</code> Companion Squads, Citadel Raid &amp; Bosses</strong><br />
      Fixed-point co-op companions (<em>Lin Wan</em>, <em>Su Shusheng</em>, <em>Zhan Butou</em>) with AEGIS pathing, 3 signature co-op combos, Stormveil Citadel Raid, and 6-tier Sekiro/Wukong ACT duels.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-gi-tombs-interiors.gif" alt="M87 and M88 AFTERLIGHT 5-bounce 6-lobe interior GI in Qinghe Winehouse, Jimenez IGN volumetric shafts, Underground Tomb-City 3-mirror optical relay puzzle, and Tomb Guardian boss" width="100%" />
      <br />
      <strong><code>M87–M88</code> AFTERLIGHT 6-Lobe GI &amp; Tomb Optical Puzzles</strong><br />
      5-bounce 6-lobe interior GI, Jimenez IGN volumetric incense &amp; skylight shafts, <code>2K</code> weathered Song PBR, and subterranean 3-mirror optical beam puzzles.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-festivals-anatomy-hud.gif" alt="M84 and M86 Lin'an West Lake interactive lantern-boat boarding, playable Chabaixi tea-art pavilion, and live F12 4-tab Song Resident Anatomy HUD with AEGIS crowd tracking" width="100%" />
      <br />
      <strong><code>M84</code> / <code>M86</code> Living Festivals &amp; Live <code>F12</code> Anatomy HUD</strong><br />
      Interactive West Lake lantern-boat boarding, playable <em>Chabaixi</em> tea-art &amp; wishing lanterns, paired with the live <code>F12</code> 4-tab Resident Anatomy HUD and AEGIS fixed-point CBF.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m97-empire100-dualview.gif" alt="M96-M97 100% Song Empire 23/23 circuits and 31/31 regions: Dual ISO Cutaway to ArchViz Dev F10 switch, Zigong Zhuotong bamboo salt well, Dunhuang Mogao camel bazaar, and Su Causeway lantern boats" width="100%" />
      <br />
      <strong><code>100%</code> Empire (<code>31 / 31</code> Regions) &amp; Dual ISO / ArchViz <code>[F10]</code></strong><br />
      All <code>23 / 23</code> Northern Song circuits in Full 3D (<code>AR7 86/86</code>), seamless Project Zomboid ISO cutaway ↔ ArchViz Dev <code>[F10]</code>, <code>&lt;= 3</code> GPU LRU streaming, and live <code>[M]</code> SRTM Atlas with <code>19</code> quest pins.
    </td>
  </tr>
</table>

---

## Telemetry

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/critics-benchmarks-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/critics-benchmarks-light.svg">
    <img src="docs/charts/critics-benchmarks-light.svg" alt="Jianghu M111 12-Discipline Critic scores, 9/9 Domain Reality Check, Zen 5 kernel speedups, and 60 Hz runtime telemetry" width="100%" />
  </picture>
</p>

- **Report-70 Honest Ledger, West Lake/Qinghe Craft &amp; Guoman (`M97–M111`):** **`87.8%` Honest Completion** (`97.6%` breadth vs `86.1%` depth · `0` Crit / `0` High · hash `ba0680f66c9f6c62`), West Lake skiff/causeway &amp; Qinghe 4-rafter roofs/fitted coats (`M111`), live `60 Hz` skinned-vertex `TriangleBvh` + `FurnAffordanceSDF` (`64` actors `97.55 → 0.000 mm` in **`260 µs`**), `45` Khronos Wave-5 `BC7`/`BC5` `KTX2` + `16/16` upgraded Wave 1–4 GLBs (`11.05×`), and zero-recompile `Guoman Huijuan` ↔ `Song Photoreal` (`[Ctrl+F8]`/`[O]`) + ZH-default UI.
- **`100%` Empire Atlas, `8`-Chapter Campaign &amp; Outer Bosses (`M94–M106`):** **`23 / 23` circuits (`100.0%` Full 3D)** · **`31 / 31` playable regions** (`AR7 86/86`, `M96` `96.0/100` photoreal / `94.0 S`), `8`-chapter biopic campaign + `23`-circuit conserved crises + `32`-source spatial acoustics (`< 0.02 ms`) + `8/8` SLM firewall (`M105`), and `10` outer bosses + `10` secret crypts (`M106`).
- **Empirical Song World &amp; Dual-Critic QA (`9 / 9 PASS`, `98.13%`):** Real SRTM/ETOPO terrain (`max 5,530 m`), 1080 CE `15.89M`-household census, *Yingzao Fashi* DSM truss FEM (`min_FoS = 9.24`) + `SceneBvh`, 6-pillar anthro/ethic forensics, and zero-bullwhip 6-layer DAG.
- **Deterministic Zen 5 Frontier Scale:** `20M`-resident Song Empire / `100K` SoA in **`0.073 ms/tick`** (`99.6%` 60 Hz headroom), **`55–67M rd/s`** bit-exact parallel living, **`642` Rust unit tests** (`0` warnings across all 5 crates), **`21 / 21`** auto-ratcheting critic gates, and `144K`-tick 9-persona playtester (`0` defects).

---

## Architecture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/architecture-light.svg">
    <img src="docs/charts/architecture-light.svg" alt="Jianghu 4-stage Rust and Bevy workspace pipeline: jianghu_core, jianghu_world, jianghu_sim, jianghu_client" width="100%" />
  </picture>
</p>

---

## Comparison

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia RPGs | Indie Wuxia Sandboxes | Soulslike RPGs | Retro Wuxia MMOs |
| --- | --- | --- | --- | --- | --- |
| **Critics & History** | **12-Disc (`Grade S`) + `9/9` Domain (`98.1%`)**: DSM FEM, SRTM DEM, 1080 CE census | Stylized historical | Fictionalized stats | Dark fantasy | Stylized MMO zones |
| **World Scale** | **`23/23` circuits (`100%` 3D) · `31/31` playable regions (`<=3` GPU LRU)** + 16 Bosses + 16 Crypts | Curated hubs | Node overworlds | Handcrafted map | Sharded zones |
| **Combat & Physics** | **Posture-first ACT + `60 Hz` ZeroClip BVH (`260 µs`) + AFTERLIGHT GI + Guoman ↔ Photoreal** | UE5 melee; static hubs | Turn-based / 2D | Stamina melee | Tab-target hotbars |
| **Determinism & Perf** | **Pure Rust/Bevy (`642` Rust tests, `0` warn), `0.073 ms` SoA, `55–67M rd/s`, `AVX-512`** | Closed UE5/C++ | Unity/C# | Closed C++ | Closed server MMO |
| **Runtime & Model** | **100% local offline native binary, `$0` cloud / zero P2W** | Commercial / F2P | Commercial | Commercial | F2P / subscription |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools / Windows SDK, and a Vulkan GPU.

```powershell
# Build and launch the interactive Bevy 0.20 3D client (ZH-default ISO + Guoman Huijuan)
./tools/bevy_dev.ps1 -Action Play -Release

# Run full workspace verification (fmt + 642 release tests + clippy -D warnings)
./tools/bevy_dev.ps1 -Action Verify -Release

# Run Honest Gap Ledger, ZeroClip v15 Audit, Domain Reality & Combat Critic
./tools/bevy_dev.ps1 -Action GapAuditM97
./tools/bevy_dev.ps1 -Action ZeroClipAuditM99
./tools/bevy_dev.ps1 -Action DomainAuditM53
./tools/bevy_dev.ps1 -Action CombatCriticM80
```

**Controls:** `WASD` move · `LMB`/`RMB` strike &amp; deflect · `G` companion squad (`Alt+1..3` combos) · `Ctrl+G` Heluo branching story · `B` Song Banquet Tournament · `F4` 4-season weather · `F5` festivals · `F8` scout / `Ctrl+F8` (`O`) `Guoman Huijuan` ↔ `Song Photoreal` · `F9` `2.39:1` CinemaScope · `F10` ISO Play ↔ ArchViz Dev · `F11` live `中 / 中·EN / EN` · `F12` Resident Anatomy &amp; R70 HUD (`Shift+F12` record playtest) · `M` Worldview Map.

---

## Archive

<details>
<summary><strong><code>M111</code> <code>100%</code> Empire Map, Guoman Plate, Contact Sheets (<code>M97</code> → <code>M94</code>) &amp; Release Archive</strong></summary>

<br />

![M110 Guoman Huijuan hand-painted ink-wash cutscene plate: Qinghe Village Hearth Oath](rust/assets/ui/guoman/cutscene_qinghe_hearth_oath.png)

![M111 100% Song Empire SRTM Worldview Atlas: 23/23 circuits Full 3D, 31/31 playable regions, 87.8% honest completion, full Chinese localization](reports/bevy_showcase/world_map_coverage.png)

![M97 Dual View Modes (Project Zomboid ISO Play vs ArchViz Dev F10) and Report-70 Gap Ledger — 16 CinemaScope keyframes (95.18 12-Discipline Critic Grade S, 93.7 SOTA Grade S)](reports/bevy_showcase/m97_contact_sheet.jpg)

![M96 Wave 5B Final Graduation: 100.0% Song Empire 23/23 Circuits Full 3D and 31/31 Playable Regions (96.0/100 Photorealism, 94.0 SOTA Grade S, 16/16 S/A, AR7 86/86)](reports/bevy_showcase/m96_contact_sheet.jpg)

![M95 Dynamic Imperial Bounty and Merchant Guild Commission Board (AR7 82/82)](reports/bevy_showcase/m95_contact_sheet.jpg)

![M94 Wave 5A Corridor Cities: Jingdezhen Porcelain Kilns, Wuchang Yellow Crane Tower and Lushan White Deer Grotto (AR7 80/80)](reports/bevy_showcase/m94_contact_sheet.jpg)

- **Latest Release Pack (`M94–M110`, [`showcase-2026-12-18-m110`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-18-m110)):** `1080p` `M97` Dual-View &amp; `100%` Empire showcase reel + clean &amp; annotated `M94–M97` CinemaScope sheets + `M110` `world_map_coverage.png` + `SHA256SUMS.txt`
- **Archived Releases:**
  [`showcase-2026-12-14-m93`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m93) (`M93` Atlas) ·
  [`showcase-2026-12-14-m92`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m92) (`M90–M92` sheets) ·
  [`showcase-2026-12-14-m89`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m89) (`M82–M89` sheets) ·
  [`showcase-2026-12-14-m81`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m81) (`M72–M81` sheets) ·
  [`showcase-2026-12-13-m71`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m71) (`M69–M71` Continent) ·
  [`showcase-2026-12-13-m68`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m68) (`M58–M68`) ·
  [`showcase-2026-12-13`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13) (`M41–M44` 1080p reels) ·
  [`showcase-2026-12-12-m40`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12-m40) (`M39–M40` 1080p) ·
  [`showcase-2026-12-12`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12) (`M24–M38` 1080p, 9 reels) ·
  [`showcase-2026-12-11`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11) (`M1–M23` 720p, 5 reels)

</details>

<details>
<summary><strong>Latest QA Audits (<code>M94–M110</code>), Workspace Crates &amp; Direct Cargo Launch</strong></summary>

<br />

- **QA &amp; Engineering Audits:** [`M97_GAP_COMPLETION_LEDGER.md`](reports/bevy_showcase/M97_GAP_COMPLETION_LEDGER.md) · [`PROJECT_WIDE_DEFECT_UBIQUITY_AUDIT.md`](reports/bevy_showcase/PROJECT_WIDE_DEFECT_UBIQUITY_AUDIT.md) · [`SYSTEMIC_AND_CROSS_ENGINE_DEFECT_AUDIT.md`](reports/bevy_showcase/SYSTEMIC_AND_CROSS_ENGINE_DEFECT_AUDIT.md) · [`M107_ASSET_PBR_UPGRADE_AUDIT.md`](reports/bevy_showcase/M107_ASSET_PBR_UPGRADE_AUDIT.md) · [`M105_LIVING_CAMPAIGN_AUDIT.md`](reports/bevy_showcase/M105_LIVING_CAMPAIGN_AUDIT.md) · [`M99_ZEROCLIP_SDF_AUDIT.md`](reports/bevy_showcase/M99_ZEROCLIP_SDF_AUDIT.md)
- **Workspace Crates:** `rust/crates/jianghu_core` · `rust/crates/jianghu_world` · `rust/crates/jianghu_sim` · `rust/crates/jianghu_client` · `rust/crates/jianghu_bench`
- **Direct Cargo Launch:** `cd rust; cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000`

</details>

---

## License

Copyright © ForTe13X. All Rights Reserved — see [`LICENSE`](LICENSE).
